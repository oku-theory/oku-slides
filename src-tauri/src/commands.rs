//! Commandes de l'interface et réactions aux événements des fenêtres.
//!
//! Le travail (rendu, lecture de fichiers, fenêtres) tourne hors du fil
//! principal (`blocking`, `spawn_blocking`) : le fil principal ne verrouille
//! jamais l'espace de travail, ni ne fabrique ou détruit de fenêtre lui-même.

use std::path::PathBuf;
use std::sync::PoisonError;
use std::sync::atomic::Ordering;

use oku_slides_agent::{AgentCommand, CloseDecision, ReportFrom};
use oku_slides_session::{AGENT_WINDOW_LABEL, Request, Workspace, WorkspaceRequest};
use oku_slides_stt::{Status, Stt, SttRequest};
use serde::de::DeserializeOwned;
use tauri::ipc::Response;
use tauri::{AppHandle, Manager};

use crate::state::{AppState, CLOSING};
use crate::windows;

/// Travail bloquant hors du fil principal ; sa panique devient une erreur.
///
/// `f` reçoit l'`AppHandle` (pour `windows::sync` et consorts) et l'état de
/// l'app, tous deux prêts sur ce fil dédié.
pub async fn blocking<T: Send + 'static>(
    app: &AppHandle,
    f: impl FnOnce(&AppHandle, &AppState) -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    let app = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.try_state::<AppState>().ok_or_else(|| "app not ready".to_owned())?;
        f(&app, &state)
    })
    .await
    .map_err(|e| e.to_string())?
}

/// `changes` : les fenêtres sont à resynchroniser après la requête.
/// `focus` : la fenêtre visée doit passer au premier plan.
///
/// Exhaustif à dessein : une variante ajoutée à `WorkspaceRequest` sans
/// mise à jour ici ne compile plus.
fn classify(req: &WorkspaceRequest) -> (bool, bool) {
    match req {
        // `SameDeck` ne change pas la vue : sa réponse est rendue telle quelle ; `PasteElement`
        // returns its target's snapshot and changes only that deck (`changed_deck`);
        // `SetLocale` et `SetScheme` ne touchent qu'aux réglages, pas aux onglets.
        WorkspaceRequest::View
        | WorkspaceRequest::Messages
        | WorkspaceRequest::SetLocale { .. }
        | WorkspaceRequest::Scheme
        | WorkspaceRequest::SetScheme { .. }
        | WorkspaceRequest::SameDeck { .. }
        | WorkspaceRequest::PasteElement { .. }
        | WorkspaceRequest::Clip
        | WorkspaceRequest::SetClip { .. }
        | WorkspaceRequest::PackOpener { .. } => (false, false),
        WorkspaceRequest::NewTab { .. }
        | WorkspaceRequest::Activate { .. }
        | WorkspaceRequest::Close { .. }
        | WorkspaceRequest::Reorder { .. }
        | WorkspaceRequest::CloseWindow { .. }
        | WorkspaceRequest::DetachAgent
        | WorkspaceRequest::AttachAgent
        | WorkspaceRequest::ImportPicked { .. }
        | WorkspaceRequest::DismissImportPicks { .. } => (true, false),
        WorkspaceRequest::OpenTab { .. }
        | WorkspaceRequest::ImportTab { .. }
        | WorkspaceRequest::OpenHelp { .. }
        | WorkspaceRequest::NewWindow
        | WorkspaceRequest::MoveTab { .. }
        | WorkspaceRequest::OpenPack { .. }
        | WorkspaceRequest::OpenTheme { .. }
        | WorkspaceRequest::NewPack { .. }
        | WorkspaceRequest::NewTheme { .. }
        | WorkspaceRequest::OpenKnowledge { .. }
        | WorkspaceRequest::OpenDataCanvas { .. }
        | WorkspaceRequest::FocusTab { .. } => (true, true),
    }
}

/// L'évènement diffusé à toutes les fenêtres avec la réponse, s'il y en a un.
///
/// Le schéma et la langue valent pour l'app entière : chaque fenêtre (celle de
/// l'agent comprise) les suit ; la langue part avec ses messages (`messages`).
/// Seule une requête sans resynchronisation des fenêtres (`classify`) est diffusée.
///
/// Exhaustif à dessein, comme `classify` : un réglage ajouté doit dire s'il vaut
/// pour toutes les fenêtres.
fn broadcast(req: &WorkspaceRequest) -> Option<&'static str> {
    match req {
        WorkspaceRequest::SetScheme { .. } => Some("scheme"),
        WorkspaceRequest::SetLocale { .. } => Some("messages"),
        // L'élément copié vaut pour toutes les fenêtres : celle qui l'envoie ignore son écho.
        WorkspaceRequest::SetClip { .. } => Some("clip"),
        WorkspaceRequest::View
        | WorkspaceRequest::Messages
        | WorkspaceRequest::Scheme
        | WorkspaceRequest::SameDeck { .. }
        | WorkspaceRequest::PasteElement { .. }
        | WorkspaceRequest::Clip
        | WorkspaceRequest::NewTab { .. }
        | WorkspaceRequest::Activate { .. }
        | WorkspaceRequest::Close { .. }
        | WorkspaceRequest::Reorder { .. }
        | WorkspaceRequest::CloseWindow { .. }
        | WorkspaceRequest::DetachAgent
        | WorkspaceRequest::AttachAgent
        | WorkspaceRequest::OpenTab { .. }
        | WorkspaceRequest::ImportTab { .. }
        | WorkspaceRequest::OpenHelp { .. }
        | WorkspaceRequest::NewWindow
        | WorkspaceRequest::MoveTab { .. }
        | WorkspaceRequest::ImportPicked { .. }
        | WorkspaceRequest::DismissImportPicks { .. }
        | WorkspaceRequest::OpenPack { .. }
        | WorkspaceRequest::OpenTheme { .. }
        | WorkspaceRequest::NewPack { .. }
        | WorkspaceRequest::NewTheme { .. }
        | WorkspaceRequest::OpenKnowledge { .. }
        | WorkspaceRequest::OpenDataCanvas { .. }
        | WorkspaceRequest::FocusTab { .. }
        | WorkspaceRequest::PackOpener { .. } => None,
    }
}

/// Diffuse `json` (une réponse déjà sérialisée) à toutes les fenêtres sous `event`.
fn emit_json(app: &AppHandle, event: &str, json: &str) {
    use tauri::Emitter;
    let sent = serde_json::from_str::<serde_json::Value>(json)
        .map_err(|e| e.to_string())
        .and_then(|value| app.emit(event, value).map_err(|e| e.to_string()));
    if let Err(e) = sent {
        tracing::warn!(event, error = %e, "réponse non diffusée");
    }
}

/// A request's JSON read as `T` once within `MAX_APPLY_BYTES`, the cap `serve` puts on its
/// apply routes; past it, the localized refusal.
fn capped<T: DeserializeOwned>(app: &AppHandle, req: serde_json::Value) -> Result<T, String> {
    read_capped(req, |e| {
        app.try_state::<AppState>().map_or_else(|| "app not ready".to_owned(), |state| state.refuse(e))
    })
}

/// [`capped`] without Tauri: `refuse` turns the size refusal into its message.
fn read_capped<T: DeserializeOwned>(
    req: serde_json::Value,
    refuse: impl FnOnce(&oku_slides_session::SessionError) -> String,
) -> Result<T, String> {
    if let Err(e) = oku_slides_session::check_request_size(&req) {
        return Err(refuse(&e));
    }
    serde_json::from_value(req).map_err(|e| e.to_string())
}

/// Une requête pour l'onglet `tab`.
///
/// The detached agent window may send only its allowlist (`check_agent_request`, t-1469).
#[tauri::command]
pub async fn request(
    app: AppHandle,
    window: tauri::WebviewWindow,
    tab: String,
    req: serde_json::Value,
) -> Result<Response, String> {
    let req: Request = capped(&app, req)?;
    let from_agent = window.label() == AGENT_WINDOW_LABEL;
    let reply = blocking(&app, move |app, state| {
        if state.closing.load(Ordering::SeqCst) {
            return Err(CLOSING.to_owned());
        }
        if from_agent {
            let allowed = oku_slides_session::check_agent_request(&Workspace::lock(&state.workspace), &tab, &req);
            if let Err(e) = allowed {
                return Ok(Err(state.refuse(&e)));
            }
        }
        let changes_deck = req.changes_deck();
        let ((reply, changed), closed) = Workspace::closed_by(&state.workspace, |ws| Workspace::request(ws, &tab, req));
        // A deck-pack tab its owner refused, set aside by this request: its agent stops.
        state.stop_closed_agents(&closed);
        if changed {
            windows::emit_view(app);
        }
        if reply.is_ok() && changes_deck {
            // Le deck a changé : les post-its orphelins de l'agent se ferment.
            state.stack.after_change(&tab);
        }
        // A deck-pack tab's save reached its owner deck: the view, then the owner's notes.
        Workspace::drain_touched(&state.workspace, || windows::emit_view(app), |owner| state.stack.after_change(owner));
        Ok(reply.map_err(|e| state.refuse(&e)))
    })
    .await?;
    reply.map(Response::new)
}

/// Une requête de l'espace de travail ; les fenêtres suivent.
///
/// Fermer la dernière fenêtre ne la ferme pas (voir `Workspace::apply` et
/// `WorkspaceOutcome::LastWindow`) : elle quitte l'app en gardant tout, la
/// règle vit dans la session, pas seulement dans l'interface.
///
/// The detached agent window may send only its allowlist (`check_agent_workspace`, t-1469).
#[tauri::command]
pub async fn workspace(
    app: AppHandle,
    window: tauri::WebviewWindow,
    req: serde_json::Value,
) -> Result<Response, String> {
    let req: WorkspaceRequest = capped(&app, req)?;
    let from_agent = window.label() == AGENT_WINDOW_LABEL;
    let (changes, focus) = classify(&req);
    let event = broadcast(&req);
    let changed_deck = req.changed_deck().map(str::to_owned);
    let reply = blocking(&app, move |app, state| {
        if state.closing.load(Ordering::SeqCst) {
            return Err(CLOSING.to_owned());
        }
        if from_agent {
            oku_slides_session::check_agent_workspace(&Workspace::lock(&state.workspace), &req)
                .map_err(|e| state.refuse(&e))?;
        }
        let (outcome, closed) = Workspace::closed_by(&state.workspace, |ws| Workspace::apply(ws, req));
        // Onglets fermés (ou vierge remplacé) : leur agent s'arrête.
        state.stop_closed_agents(&closed);
        let outcome = outcome.map_err(|e| state.refuse(&e))?;
        // Un onglet importé à fine-tuner : son tour part dès que l'onglet existe (la vue suit).
        if let Some(tab) = outcome.tune_tab() {
            state.tune(tab);
        }
        // A paste changed its target deck: the tab bar, then the agent's orphan notes close.
        if let Some(tab) = &changed_deck {
            windows::emit_view(app);
            state.stack.after_change(tab);
        }
        // A close's flush reached owner decks: the view, then their notes (once each).
        Workspace::drain_touched(&state.workspace, || windows::emit_view(app), |owner| state.stack.after_change(owner));
        if outcome.is_last_window() {
            // The windows' close guards run first (t-1377); the exit follows on its own task.
            crate::quit::exit(app);
            return Ok(outcome.into_json());
        }
        if changes {
            let view = windows::sync(app, None, focus);
            serde_json::to_string(&view).map_err(|e| e.to_string())
        } else {
            let json = outcome.into_json();
            if let Some(event) = event {
                emit_json(app, event, &json);
            }
            Ok(json)
        }
    })
    .await?;
    Ok(Response::new(reply))
}

/// Quits keeping everything, after every window's close guards (the UI's last-window fallback).
#[tauri::command]
#[expect(clippy::needless_pass_by_value, reason = "a Tauri command takes its arguments by value")]
pub fn quit(app: AppHandle) {
    crate::quit::exit(&app);
}

/// The largest agent-link message relayed, as serialized JSON.
///
/// An `insert` carries a draft of at most `MAX_DRAFT_BYTES`, each byte escaped to at most six in
/// JSON (`\u0001`), plus a short envelope.
const MAX_LINK_BYTES: usize = oku_slides_agent::MAX_DRAFT_BYTES * 6 + 64 * 1024;

/// Whether `msg` may be relayed: a JSON object of at most `MAX_LINK_BYTES` serialized.
///
/// The pages validate each message's shape (zod); the host only bounds what any window may emit.
fn validate_link(msg: &serde_json::Value) -> Result<(), &'static str> {
    if !msg.is_object() {
        return Err("agent-link: not an object");
    }
    let bytes = serde_json::to_vec(msg).map_err(|_| "agent-link: not serializable")?.len();
    if bytes > MAX_LINK_BYTES {
        return Err("agent-link: message too large");
    }
    Ok(())
}

/// Relays an agent-link message to every window, the sender too (t-1469).
///
/// Webviews may not emit events themselves: the agent window shows content from the agent.
/// Async so that sizing a long draft runs off the main thread.
#[tauri::command]
pub async fn agent_link(app: AppHandle, msg: serde_json::Value) -> Result<(), String> {
    use tauri::Emitter;
    validate_link(&msg)?;
    app.emit("agent-link", msg).map_err(|e| e.to_string())
}

/// Dictation, off the main thread: a request may block on the microphone or the disk.
#[tauri::command]
pub async fn stt(engine: tauri::State<'_, Stt>, req: SttRequest) -> Result<Status, String> {
    let engine = Stt::clone(&engine);
    tauri::async_runtime::spawn_blocking(move || engine.handle(req)).await.map_err(|e| e.to_string())
}

/// Agent d'un onglet : consigne, annulation, nouvelle conversation, action
/// d'une surface, reprise du fil (chaque commande nomme son onglet).
///
/// Hors du fil principal (`blocking`) : une action de surface (réglage,
/// variante) applique au deck par `AppSessions`, qui verrouille l'espace de
/// travail et redessine les barres d'onglets (`windows::emit_view`).
#[tauri::command]
pub async fn agent(app: AppHandle, window: tauri::WebviewWindow, req: AgentCommand) -> Result<(), String> {
    let label = window.label().to_owned();
    blocking(&app, move |_, state| {
        if state.closing.load(Ordering::SeqCst) {
            return Err(CLOSING.to_owned());
        }
        let from = ReportFrom::of(&state.workspace, &req, Some(&label));
        state.stack.handle_from(req, &from)
    })
    .await
}

/// The agent's close decision `id`, taken once by the window it targets.
///
/// Off the main thread (`blocking`): the hub table is locked. Another window, an
/// unknown, expired or already taken id all give `None`: the page then asks.
#[tauri::command]
pub async fn take_close_decision(
    app: AppHandle,
    window: tauri::WebviewWindow,
    id: String,
) -> Result<Option<CloseDecision>, String> {
    let label = window.label().to_owned();
    blocking(&app, move |_, state| Ok(state.stack.take_close_decision(&label, &id))).await
}

/// `candidate` est-il plus récent que le dernier focus appliqué ?
///
/// Extraite pour le test : les numéros ne se recroisent jamais (compteur
/// entier, jamais remis à zéro), donc « plus récent » est un simple `>`.
fn is_newer(candidate: u64, last_applied: u64) -> bool {
    candidate > last_applied
}

/// Une fenêtre passe au premier plan.
///
/// Le numéro est pris ici, sur le fil principal, à l'arrivée de
/// l'événement : l'ordre d'arrivée fait foi. Le travail (verrou de l'espace
/// de travail, jamais abandonné s'il est occupé, pour ne jamais perdre un
/// focus) tourne ensuite hors du fil principal (`spawn_blocking`) ; comme
/// plusieurs tâches peuvent se chevaucher et finir dans le désordre, chacune
/// n'applique son focus que s'il est plus récent que le dernier appliqué
/// (`is_newer`, sous le même verrou que `Workspace::focus`).
pub fn focused(app: &AppHandle, label: &str) {
    // La fenêtre de l'agent n'est pas une fenêtre de l'espace de travail : la cible ne change pas.
    if !oku_slides_session::is_window_label(label) {
        return;
    }
    let Some(state) = app.try_state::<AppState>() else { return };
    let seq = state.focus_seq.fetch_add(1, Ordering::SeqCst) + 1;
    let app = app.clone();
    let label = label.to_owned();
    tauri::async_runtime::spawn_blocking(move || {
        let Some(state) = app.try_state::<AppState>() else { return };
        let mut ws = Workspace::lock(&state.workspace);
        let mut last = state.focus_applied.lock().unwrap_or_else(PoisonError::into_inner);
        if !is_newer(seq, *last) {
            return;
        }
        *last = seq;
        drop(last);
        let before = ws.focused().to_owned();
        if let Err(e) = ws.focus(&label) {
            // Une fenêtre en cours de création n'y est pas encore.
            tracing::debug!(label, error = %e.one_line(), "focus ignoré");
            return;
        }
        let changed = ws.focused() != before;
        // `emit_view` prend le verrou de `sync` puis celui de l'espace de travail : rendre celui-ci d'abord.
        drop(ws);
        if changed {
            // La fenêtre de l'agent suit l'onglet actif de la fenêtre au premier plan.
            windows::emit_view(&app);
        }
    });
}

/// Fermeture native demandée (bouton, ⌘W du système, Alt+F4).
///
/// La dernière fenêtre quitte l'app en gardant tout, sans passer par la
/// page ; une autre prévient sa page, qui pose la question pour ses onglets
/// modifiés. Espace de travail occupé (`try_workspace` refuse) : on
/// transmet à la page par prudence — si c'était bien la dernière fenêtre,
/// `workspace` (ci-dessus) le redécouvrira atomiquement à la prochaine
/// `close_window` et quittera alors (même prédicat, `Workspace::is_only_window`,
/// utilisé ici en aperçu hors verrou et là-bas sous verrou).
pub fn close_requested(app: &AppHandle, label: &str) {
    use tauri::Emitter;
    let last = app.try_state::<AppState>().and_then(|state| Some(state.try_workspace()?.is_only_window(label)));
    if last == Some(true) {
        crate::quit::exit(app);
        return;
    }
    if let Err(e) = app.emit_to(label, "close-requested", ()) {
        tracing::warn!(label, error = %e, "fermeture non transmise");
    }
}

/// Ouvre des fichiers reçus, hors du fil principal ; la fenêtre active passe devant.
///
/// `AppState::closing` est vérifié une fois ici, avant de verrouiller quoi
/// que ce soit : une économie (rien engagé pour rien juste avant de quitter),
/// pas la garantie — une seconde instance ou macOS (`RunEvent::Opened`)
/// peuvent transmettre des fichiers pendant que `Workspace::settle` avance
/// entre-temps. La garantie vient de `Workspace` lui-même, qui refuse chaque
/// fichier sous son propre verrou une fois `closed` posé (voir
/// `Workspace::open_files` et `apply` sur `OpenTab`).
pub fn open_files(app: &AppHandle, files: Vec<PathBuf>) {
    if files.is_empty() {
        return;
    }
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let synced = blocking(&app, move |app, state| {
            if state.closing.load(Ordering::SeqCst) {
                return Err(CLOSING.to_owned());
            }
            let ((), closed) = Workspace::closed_by(&state.workspace, |ws| Workspace::open_files(ws, &files));
            // Un onglet vierge remplacé par un fichier : son agent s'arrête.
            state.stop_closed_agents(&closed);
            Ok(windows::sync(app, None, true))
        })
        .await;
        if let Err(e) = synced {
            tracing::warn!(error = %e, "fichiers reçus non ouverts");
        }
    });
}

#[cfg(test)]
#[path = "commands_tests.rs"]
mod commands_tests;
