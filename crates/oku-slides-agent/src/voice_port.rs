//! La dictée et l'état de l'agent de l'app pour la boîte des réglages et les outils.
//!
//! [`AppVoice`] est le seul écrivain des réglages de la dictée : clics de la boîte
//! (`Origin::User`) et outils de l'agent (`Origin::Agent`) passent par lui. L'agent et son
//! modèle se choisissent dans `config.toml`, jamais ici.
//!
//! Lock: `edit` covers reading and writing the dictation settings (`Stt::configure` writes to disk).

use std::sync::{Arc, Mutex};

use oku_slides_i18n::Localizer;
use oku_slides_mcp::{
    ApiTarget, Checked, Diagnosis, DictationDiagnosis, Origin, VoiceApplied, VoiceError, VoiceErrorKind, VoicePort,
};
use oku_slides_session::{
    ApiView, DICTATION_LANGUAGES, DictationLanguage, DictationPatch, DictationView, DownloadView, ModelKind, ModelView,
    VoiceEvent, VoiceView,
};
use oku_slides_stt::{
    ApiAccessProblem, Config, Model, ModelInfo, SILENCE_RANGE, Speaker, State, Status, Stt, api_access_problem,
    format_api_headers, normalized_url, parse_api_headers, url_host, valid_api_headers, valid_api_model,
    valid_api_version, valid_key_env,
};
use tokio::sync::watch;

use crate::choice::AgentChoice;

/// Un refus de sorte `kind`.
fn refused(kind: VoiceErrorKind) -> VoiceError {
    VoiceError::new(kind)
}

/// Annuler n'est permis que pendant un téléchargement : `Stt::cancel` couperait une dictée.
pub(crate) fn cancel_dictation_allowed(state: State) -> bool {
    state == State::Downloading
}

/// Une demande de l'agent non confirmée alors qu'il fallait confirmer : l'état a changé.
fn confirmed(checked: &Checked, origin: &Origin) -> Result<(), VoiceError> {
    match origin {
        Origin::Agent { confirmed: false, .. } if checked.needs_confirmation() => Err(refused(VoiceErrorKind::Changed)),
        Origin::User | Origin::Agent { .. } => Ok(()),
    }
}

/// Un modèle de la dictée, tel que la boîte le montre.
fn model_view(m: &ModelInfo) -> ModelView {
    let kind = match m.id {
        Model::Api => ModelKind::Api,
        Model::Parakeet => ModelKind::Local,
    };
    ModelView { id: m.id.id().into(), kind, size: m.size, installed: m.installed, available: m.available }
}

/// La dictée telle que la boîte la montre ; une langue vide vaut la détection.
fn dictation_view(s: &Status) -> DictationView {
    let config = &s.config;
    // « Installé » pour l'API : la variable de la clé est posée (sa valeur n'est jamais lue ici).
    let key_found = s.models.iter().any(|m| m.id == Model::Api && m.installed);
    DictationView {
        model: config.model.id().into(),
        models: s.models.iter().map(model_view).collect(),
        language: config.language.clone().filter(|c| !c.is_empty()),
        auto_stop: config.auto_stop,
        silence: config.silence,
        hands_free: config.hands_free,
        api: ApiView {
            url: config.api.url.clone(),
            model: config.api.model.clone(),
            key_env: config.api.key_env.clone(),
            api_version: config.api.api_version.clone(),
            headers: format_api_headers(&config.api.headers),
            key_found,
            missing: s.api_missing.clone(),
        },
        download: s.download.as_ref().map(|d| DownloadView {
            model: d.model.id().into(),
            received: d.received,
            total: d.total,
        }),
        idle: s.state.accepts_settings(),
    }
}

/// The dictation for the `diagnose` tool: microphone, engine, its files, language.
///
/// Reads the disk (model files) and the microphone permission, never asking it.
fn dictation_diagnosis(stt: &Stt) -> DictationDiagnosis {
    let status = stt.status();
    DictationDiagnosis {
        microphone: stt.microphone().id().to_owned(),
        engine: status.config.model.id().to_owned(),
        model: stt.model_files(&status).id().to_owned(),
        language: status.config.language.clone().filter(|c| !c.is_empty()).unwrap_or_else(|| "auto".to_owned()),
    }
}

/// Vérifie `patch` sur l'état `status` ; rend ce qu'il faut confirmer et les réglages qui en résultent.
fn check_patch(status: &Status, patch: &DictationPatch, origin: &Origin) -> Result<(Checked, Config), VoiceError> {
    let agent = matches!(origin, Origin::Agent { .. });
    if !status.state.accepts_settings() {
        return Err(refused(VoiceErrorKind::Busy));
    }
    if agent && patch.touches_api_target() {
        return Err(refused(VoiceErrorKind::ApiReservedToUser));
    }
    let old = &status.config;
    let mut new = old.clone();
    if let Some(id) = &patch.model {
        new.model = Model::from_id(id).ok_or_else(|| refused(VoiceErrorKind::UnknownModel))?;
    }
    let info = status.models.iter().find(|m| m.id == new.model);
    if new.model != old.model && !info.is_some_and(|m| m.available) {
        return Err(refused(VoiceErrorKind::Unavailable));
    }
    match &patch.language {
        None => {}
        Some(DictationLanguage::Auto) => new.language = None,
        Some(DictationLanguage::Code(code)) => {
            let listed = DICTATION_LANGUAGES.iter().any(|(c, _)| c == code);
            if !listed && old.language.as_deref() != Some(code.as_str()) {
                return Err(refused(VoiceErrorKind::BadLanguage));
            }
            new.language = Some(code.clone());
        }
    }
    if let Some(auto_stop) = patch.auto_stop {
        new.auto_stop = auto_stop;
    }
    if let Some(silence) = patch.silence {
        if !SILENCE_RANGE.contains(&silence) {
            return Err(refused(VoiceErrorKind::BadSilence));
        }
        new.silence = silence;
    }
    hands_free::check_hands_free(patch, agent, &mut new)?;
    if let Some(url) = &patch.api_url {
        new.api.url = normalized_url(url).ok_or_else(|| refused(VoiceErrorKind::BadUrl))?;
    }
    if let Some(key_env) = &patch.api_key_env {
        if !valid_key_env(key_env) {
            return Err(refused(VoiceErrorKind::BadKeyEnv));
        }
        new.api.key_env.clone_from(key_env);
    }
    if let Some(version) = &patch.api_version {
        if !valid_api_version(version) {
            return Err(refused(VoiceErrorKind::BadApiVersion));
        }
        new.api.api_version.clone_from(version);
    }
    if let Some(headers) = &patch.api_headers {
        // Rules across fields (an Azure deployment name) wait for use: the box saves one field
        // at a time, and any order must reach a valid whole.
        new.api.headers = parse_api_headers(headers)
            .filter(|h| valid_api_headers(h))
            .ok_or_else(|| refused(VoiceErrorKind::BadApiHeaders))?;
    }
    if let Some(model) = &patch.api_model {
        if !valid_api_model(model) {
            return Err(refused(VoiceErrorKind::BadApiModel));
        }
        new.api.model.clone_from(model);
    }
    if patch.api_url.is_some()
        || patch.api_key_env.is_some()
        || patch.api_version.is_some()
        || patch.api_headers.is_some()
        || patch.api_model.is_some()
    {
        // Query parameters saved by 7.0.0 or earlier are not migrated (t-1233): entering the settings drops them.
        new.api.legacy_query.clear();
    }
    let mut checked = Checked { unchanged: new == *old, ..Checked::default() };
    // L'agent fait passer la dictée par l'API : l'adresse et la variable de l'utilisateur, revérifiées.
    if agent && new.model == Model::Api && old.model != Model::Api {
        let url = normalized_url(&old.api.url).ok_or_else(|| refused(VoiceErrorKind::BadUrl))?;
        // Each field is checked on write; the Azure deployment name depends on another, and
        // settings saved by 7.0.0 or earlier keep their query parameters until one API field is written.
        if let Some(problem) = api_access_problem(&old.api) {
            return Err(refused(match problem {
                ApiAccessProblem::KeyEnv => VoiceErrorKind::BadKeyEnv,
                ApiAccessProblem::Version => VoiceErrorKind::BadApiVersion,
                ApiAccessProblem::Headers => VoiceErrorKind::BadApiHeaders,
                ApiAccessProblem::Deployment => VoiceErrorKind::BadApiModel,
            }));
        }
        let host = url_host(&url).ok_or_else(|| refused(VoiceErrorKind::BadUrl))?;
        let variables = old.api.variables().into_iter().map(str::to_owned).collect();
        checked.api = Some(ApiTarget { host, url, variables, model: new.api.model.clone() });
    }
    if new.model != Model::Api
        && new.model != old.model
        && let Some(info) = info.filter(|m| !m.installed)
    {
        checked.download = Some((model_view(info), new.api.model.clone()));
    }
    Ok((checked, new))
}

/// Vérifie le téléchargement du modèle `id` ; rend ce qu'il faut confirmer et le modèle.
fn check_download(status: &Status, id: &str) -> Result<(Checked, Model), VoiceError> {
    let model = Model::from_id(id).ok_or_else(|| refused(VoiceErrorKind::UnknownModel))?;
    if model == Model::Api {
        return Err(refused(VoiceErrorKind::NotDownloadable));
    }
    let info = status
        .models
        .iter()
        .find(|m| m.id == model && m.available)
        .ok_or_else(|| refused(VoiceErrorKind::Unavailable))?;
    if info.installed {
        return Err(refused(VoiceErrorKind::Installed));
    }
    if !status.state.accepts_settings() {
        return Err(refused(VoiceErrorKind::Busy));
    }
    let download = Some((model_view(info), status.config.api.model.clone()));
    Ok((Checked { download, ..Checked::default() }, model))
}

/// La dictée de l'app ; un seul pour toute l'app, partagé par les hubs des onglets.
#[derive(Debug)]
pub(crate) struct AppVoice {
    /// La dictée de l'hôte ; `None` sans moteur de dictée.
    stt: Option<Stt>,
    /// The read-aloud's voice; `None` without one (it is then unavailable).
    speaker: Option<Speaker>,
    /// L'agent des réglages.
    choice: Arc<AgentChoice>,
    /// Avance à chaque changement que la boîte montre.
    revision: watch::Sender<u64>,
    /// Tenu pendant la lecture-écriture des réglages de la dictée.
    edit: Mutex<()>,
}

impl AppVoice {
    /// Dictation `stt`, voice `speaker` and choice `choice`; the dictation watch starts at once.
    pub(crate) fn new(stt: Option<Stt>, speaker: Option<Speaker>, choice: Arc<AgentChoice>) -> Arc<Self> {
        let voice =
            Arc::new(Self { stt: stt.clone(), speaker, choice, revision: watch::channel(0).0, edit: Mutex::new(()) });
        if let Some(stt) = stt {
            crate::stt_watch::spawn(stt, Arc::downgrade(&voice));
        }
        voice
    }

    /// La révision : elle avance à chaque changement de ce que la boîte montre.
    pub(crate) fn revision(&self) -> watch::Receiver<u64> {
        self.revision.subscribe()
    }

    /// Fait avancer la révision.
    pub(crate) fn bump(&self) {
        self.revision.send_modify(|r| *r = r.wrapping_add(1));
    }

    /// Stops the dictation and joins its transcription threads.
    ///
    /// Blocks while a dictation model loads (about 2 s): the process must not exit under that
    /// load (t-1663). Called off the async workers (`Stack::shutdown` runs in `block_on`).
    pub(crate) fn stop_dictation(&self) {
        if let Some(stt) = &self.stt {
            stt.shutdown();
        }
    }

    /// The dictation's shipped locale (chosen, else detected); `None` without dictation.
    pub(crate) fn dictation_locale(&self) -> Option<&'static str> {
        let (chosen, detected) = self.stt.as_ref()?.languages();
        crate::shortcut::dictation_locale(chosen.as_deref(), detected.as_deref())
    }

    /// Why the complex agent cannot serve a turn, localized; `None` if it seems usable.
    ///
    /// May block: reads the disk.
    pub(crate) fn availability(&self) -> Option<String> {
        self.choice.availability()
    }

    /// La langue courante de l'interface.
    pub(crate) fn localizer(&self) -> Arc<Localizer> {
        self.choice.localizer()
    }

    fn stt(&self) -> Result<&Stt, VoiceError> {
        self.stt.as_ref().ok_or_else(|| refused(VoiceErrorKind::NoDictation))
    }

    fn check_cancel_dictation(&self) -> Result<(&Stt, Checked), VoiceError> {
        let stt = self.stt()?;
        if !cancel_dictation_allowed(stt.status().state) {
            return Err(refused(VoiceErrorKind::NothingToCancel));
        }
        Ok((stt, Checked::default()))
    }

    fn apply_download(&self, id: &str, origin: &Origin) -> Result<VoiceApplied, VoiceError> {
        let stt = self.stt()?;
        let (checked, model) = check_download(&stt.status(), id)?;
        confirmed(&checked, origin)?;
        if !stt.download(model, false) {
            let busy = !stt.status().state.accepts_settings();
            return Err(refused(if busy { VoiceErrorKind::Busy } else { VoiceErrorKind::Installed }));
        }
        self.bump();
        Ok(VoiceApplied::Now)
    }
}

impl VoicePort for AppVoice {
    fn view(&self) -> VoiceView {
        let dictation = self.stt.as_ref().map(|stt| dictation_view(&stt.status()));
        VoiceView { dictation, speech: self.speech_view() }
    }

    fn refresh_voices(&self) {
        if let Some(speaker) = &self.speaker {
            speaker.refresh_voices();
        }
    }

    fn check(&self, event: &VoiceEvent, origin: &Origin) -> Result<Checked, VoiceError> {
        match event {
            VoiceEvent::Dictation(patch) => check_patch(&self.stt()?.status(), patch, origin).map(|(c, _)| c),
            VoiceEvent::DownloadDictation { model } => check_download(&self.stt()?.status(), model).map(|(c, _)| c),
            VoiceEvent::CancelDictationDownload => self.check_cancel_dictation().map(|(_, c)| c),
            VoiceEvent::Speech(patch) => self.check_speech(patch).map(|(c, _, _)| c),
        }
    }

    fn apply(&self, event: VoiceEvent, origin: Origin) -> Result<VoiceApplied, VoiceError> {
        match event {
            VoiceEvent::Dictation(patch) => self.apply_patch(&patch, &origin),
            VoiceEvent::DownloadDictation { model } => self.apply_download(&model, &origin),
            VoiceEvent::CancelDictationDownload => {
                let (stt, _) = self.check_cancel_dictation()?;
                stt.cancel();
                self.bump();
                Ok(VoiceApplied::Now)
            }
            VoiceEvent::Speech(patch) => self.apply_speech(&patch),
        }
    }

    fn diagnosis(&self) -> Diagnosis {
        Diagnosis { agent: self.choice.diagnosis(), dictation: self.stt.as_ref().map(dictation_diagnosis) }
    }
}

#[path = "voice_port_hands_free.rs"]
mod hands_free;

#[path = "voice_port_speech.rs"]
mod speech;

#[cfg(test)]
#[path = "voice_port_tests.rs"]
pub(crate) mod voice_port_tests;
