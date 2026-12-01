//! Réglages d'Oku Slides, lus une fois au démarrage.
//!
//! Trois couches, la dernière l'emporte : les défauts embarqués
//! (`config.default.toml`), `config.toml` dans le dossier de données de
//! l'app (facultatif), puis les variables d'environnement
//! `OKU_SLIDES_<SECTION>__<CLÉ>` (double soulignement pour descendre d'un niveau :
//! `OKU_SLIDES_STT__VAD__PAUSE=0.9`).

use std::collections::HashMap;
use std::num::{NonZeroU64, NonZeroUsize};
use std::path::{Path, PathBuf};

use serde::Deserialize;
use snafu::{Backtrace, ResultExt, Snafu};

/// Identifiant de l'app : même dossier que `app_data_dir` de Tauri.
pub const APP_ID: &str = "me.dartiguenave.oku-slides";

#[path = "config_agent.rs"]
mod agent;

pub use agent::{AgentPreset, AgentSettings, AgentSettingsError};

const DEFAULTS: &str = include_str!("config.default.toml");

/// Réglages illisibles (fichier ou variable d'environnement invalide).
#[derive(Debug, Snafu)]
#[snafu(display("invalid settings"))]
pub struct ConfigError {
    #[snafu(source(from(config::ConfigError, Box::new)))]
    source: Box<config::ConfigError>,
    backtrace: Backtrace,
}

/// All the app settings, one section per table of `config.toml`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct Settings {
    /// Data, model, pack and deck folders.
    pub paths: PathSettings,
    /// Depth of the undo history.
    pub history: HistorySettings,
    /// State restored on relaunch.
    pub resume: ResumeSettings,
    /// Loro sources embedded in the decks.
    pub sources: SourcesSettings,
    /// Typst rendering and widget pack limits.
    pub render: RenderSettings,
    /// Import of PPTX presentations.
    pub import: ImportSettings,
    /// Pasting images and files into the deck.
    pub paste: PasteSettings,
    /// `oku-slides serve` development server.
    pub serve: ServeSettings,
    /// Language of the messages.
    pub i18n: I18nSettings,
    /// Light or dark scheme of the UI.
    pub appearance: AppearanceSettings,
    /// Dictation pacing and thresholds.
    pub stt: SttSettings,
    /// Model downloads.
    pub models: ModelsSettings,
    /// Offered ACP agents and the active agent.
    pub agent: AgentSettings,
    /// App update checks.
    pub updates: UpdateSettings,
    /// Author recorded in the deck history.
    #[serde(default)]
    pub author: AuthorSettings,
    /// Agent token usage kept in each deck.
    pub usage: UsageSettings,
    /// What the agent reads of the deck knowledge base.
    pub knowledge: KnowledgeSettings,
}

/// Mises à jour de l'app depuis les releases GitHub.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct UpdateSettings {
    /// Chercher seul au lancement puis à intervalle régulier.
    pub check_automatically: bool,
    /// Heures entre deux recherches automatiques.
    pub check_interval_hours: std::num::NonZeroU64,
}

impl UpdateSettings {
    /// Délai entre deux recherches automatiques.
    #[must_use]
    pub fn interval(&self) -> std::time::Duration {
        std::time::Duration::from_secs(self.check_interval_hours.get().saturating_mul(3600))
    }

    /// Recherche automatique permise : réglage actif, et jamais en développement.
    #[must_use]
    pub fn auto_check(&self, debug_build: bool) -> bool {
        self.check_automatically && !debug_build
    }
}

/// Dossiers de l'app ; un dossier absent se déduit du dossier de données
/// (les decks, du dossier Documents).
#[derive(Debug, Clone, PartialEq, Default, Deserialize)]
#[non_exhaustive]
pub struct PathSettings {
    /// App data folder; absent: the system one.
    pub data: Option<PathBuf>,
    /// Downloaded models (dictation).
    pub models: Option<PathBuf>,
    /// Packs de widgets de l'utilisateur (la bibliothèque).
    pub widgets: Option<PathBuf>,
    /// Packs de layouts de l'utilisateur (la bibliothèque).
    pub layouts: Option<PathBuf>,
    /// The user's theme packs (the library).
    pub themes: Option<PathBuf>,
    /// Polices supplémentaires (TTF/OTF).
    pub fonts: Option<PathBuf>,
    /// Où s'enregistre de lui-même un deck qui n'a pas encore de fichier.
    pub decks: Option<PathBuf>,
    /// Agent instruction overrides: a `<name>.md` here replaces the embedded text of that name.
    pub instructions: Option<PathBuf>,
}

/// Largest instruction override file the agent reads, in bytes: the embedded texts are a few KiB each.
pub const MAX_INSTRUCTION_OVERRIDE_BYTES: u64 = 256 * 1024;

/// Undo history of the decks.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct HistorySettings {
    /// Transactions gardées pour annuler.
    pub limit: usize,
}

/// Reprise de l'état au relancement.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ResumeSettings {
    /// Reprises mises de côté (`*.failed-*`) gardées au lancement, par dossier.
    pub keep_failed: usize,
}

/// Secondes dans un jour.
const SECS_PER_DAY: i64 = 86_400;

/// Sources du deck (replica Loro).
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct SourcesSettings {
    /// Maximum size of a read history, in MiB.
    ///
    /// It applies to a history read from a PDF or from the resume state.
    ///
    /// Also roughly bounds the ops produced by an import.
    pub max_replica_mib: usize,
    /// Maximum decompressed size of the sources zip read from a PDF (MiB).
    ///
    /// History, assets and fonts included; also roughly bounds the
    /// output of an import (an early estimate, not a guarantee of reopening).
    pub max_sources_mib: usize,
    /// Maximum size of the store of data bases, in MiB; past it, compaction is skipped.
    pub max_store_mib: u64,
    /// Délai de compaction des nœuds supprimés (jours) ; 0 : jamais.
    pub compact_after_days: u32,
}

/// Bornes du processus de rendu.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct RenderSettings {
    /// Durée maximale d'une compilation ou d'un export Typst (ms).
    pub timeout_ms: u64,
    /// Durée totale des sondes de widgets d'un appel (ms) ; le premier fichier
    /// exécuté passe toujours, les restants sont sondés à l'appel suivant.
    pub probe_budget_ms: u64,
    /// Mémoire maximale du processus de rendu (Mio).
    pub memory_mib: u64,
    /// Taille maximale d'un message échangé avec le processus de rendu (Mio).
    pub max_frame_mib: u64,
    /// Taille maximale d'un fichier de widget d'un pack (Kio).
    pub max_widget_kib: usize,
    /// Nombre maximal de fichiers de widgets d'une version de pack, `_commun` compris.
    pub max_widgets: usize,
    /// Maximum length of an agent guide of a pack or theme, in characters.
    pub max_guide_chars: usize,
    /// Maximum duration of a data read, compaction or retype check in the data process (ms).
    pub data_timeout_ms: u64,
    /// Maximum memory of the data process (MiB).
    pub data_memory_mib: u64,
    /// Maximum duration of a query in the query process (ms).
    pub query_timeout_ms: u64,
    /// Maximum memory of the query process (MiB).
    pub query_memory_mib: u64,
}

/// Import d'une présentation (`oku-slides import`).
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ImportSettings {
    /// Hi-fi: difference (OKLab ΔE ×100) of a region that gets its slide flagged.
    ///
    /// Compared with the worst non-suspect region of each slide, against the reference
    /// render; finite and positive (the CLI rejects anything else).
    pub score_threshold: f64,
    /// Durée maximale d'une tranche du rendu de référence (ms), dans son processus de rendu.
    pub reference_timeout_ms: u64,
    /// Témoin LibreOffice (`--reference soffice`) : programmes `soffice` essayés
    /// dans l'ordre, un nom seul cherché dans `PATH`.
    pub soffice: Vec<PathBuf>,
    /// Délai de LibreOffice pour une tranche (ms) ; passé lui, il est tué.
    pub soffice_timeout_ms: u64,
    /// Attempts per slide of the agent's adjustment.
    ///
    /// One attempt: a score of a slide whose raster changed.
    pub tune_iterations: std::num::NonZeroU32,
    /// Consecutive attempts without gain before a slide leaves the adjustment.
    ///
    /// The gain is measured on the total excess.
    pub tune_stall: std::num::NonZeroU32,
    /// Attempts on the whole deck (theme, pack) of the agent's adjustment.
    ///
    /// One per scored deck state.
    pub tune_global: std::num::NonZeroU32,
    /// Maximum size of an imported `.pptx` (MiB).
    ///
    /// Checked before any read: a larger file never enters memory.
    pub max_input_mib: std::num::NonZeroU64,
    /// Witness for the reference of a hi-fi import in the app (t-905).
    ///
    /// Also the one for `oku-slides import` without `--reference`.
    pub witness: ImportWitness,
}

/// Le témoin qui rend la référence d'un import hi-fi (`[import] witness`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ImportWitness {
    /// office2pdf, dans le processus de rendu (défaut).
    Office2pdf,
    /// LibreOffice, le premier programme de `[import] soffice` trouvé.
    Soffice,
}

impl ImportSettings {
    /// [`Self::max_input_mib`] en octets.
    #[must_use]
    pub fn max_input_bytes(&self) -> u64 {
        self.max_input_mib.get().saturating_mul(1024 * 1024)
    }
}

impl SourcesSettings {
    /// [`Self::compact_after_days`] en secondes.
    #[must_use]
    pub fn compact_after_secs(&self) -> i64 {
        i64::from(self.compact_after_days).saturating_mul(SECS_PER_DAY)
    }

    /// [`Self::max_replica_mib`] en octets.
    #[must_use]
    pub fn max_replica_bytes(&self) -> usize {
        self.max_replica_mib.saturating_mul(1024 * 1024)
    }

    /// [`Self::max_sources_mib`] en octets.
    #[must_use]
    pub fn max_sources_bytes(&self) -> usize {
        self.max_sources_mib.saturating_mul(1024 * 1024)
    }

    /// [`Self::max_store_mib`] in bytes.
    #[must_use]
    pub fn max_store_bytes(&self) -> u64 {
        self.max_store_mib.saturating_mul(1024 * 1024)
    }
}

/// Bounds of what is attached to the agent's draft (`[paste]`): pasted images and, in a deck tab,
/// documents.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[non_exhaustive]
pub struct PasteSettings {
    /// Taille maximale d'une image (Mio).
    pub max_image_mib: usize,
    /// Pixels au plus d'une image, lus dans son en-tête.
    pub max_image_pixels: u64,
    /// Images au plus dans un brouillon.
    pub max_draft_images: usize,
    /// Size limit of one attached document (MiB), at most [`Self::MAX_DOCUMENT_MIB_MAX`].
    pub max_document_mib: NonZeroUsize,
    /// Documents at most in one draft.
    pub max_draft_documents: NonZeroUsize,
    /// Total size of the attachments (images and documents) a tab keeps (MiB).
    pub max_kept_mib: usize,
    /// Plus grande image envoyée à l'agent en bloc image (Mio).
    pub prompt_image_mib: usize,
    /// Plus grand côté (pixels) d'une image envoyée à l'agent en bloc image.
    pub prompt_image_max_side: u32,
    /// Taille encodée cumulée des images d'une même consigne envoyées à l'agent (Mio).
    pub prompt_total_mib: usize,
}

/// Les bornes des blocs image envoyés à l'agent avec une consigne.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PromptImageLimits {
    /// Taille encodée (base64) maximale d'une image, en octets.
    pub max_bytes: usize,
    /// Plus grand côté d'une image, en pixels.
    pub max_side: u32,
    /// Taille encodée cumulée des images d'une consigne, en octets.
    pub total_bytes: usize,
}

/// Why [`PromptImageLimits::admit`] keeps an image from the agent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageRefusal {
    /// Over `max_bytes` encoded, or a side over `max_side`.
    TooLarge,
    /// It fits alone, but not with the images already shown (`total_bytes`).
    TooHeavyTogether,
}

impl PromptImageLimits {
    /// The base64 size of `bytes` raw bytes: what the agent's API receives.
    const fn encoded_len(bytes: usize) -> usize {
        4 * bytes.div_ceil(3)
    }

    /// Whether an image of `bytes` raw bytes and largest side `side` pixels may be shown,
    /// `total` encoded bytes being already shown with the same message or read.
    ///
    /// Returns its encoded size, for the caller to add to its running total.
    ///
    /// # Errors
    ///
    /// [`ImageRefusal::TooLarge`] past `max_bytes` or `max_side` (checked first),
    /// [`ImageRefusal::TooHeavyTogether`] when `total` plus its size passes `total_bytes`.
    pub fn admit(&self, bytes: usize, side: u32, total: usize) -> Result<usize, ImageRefusal> {
        let encoded = Self::encoded_len(bytes);
        if encoded > self.max_bytes || side > self.max_side {
            return Err(ImageRefusal::TooLarge);
        }
        if total.saturating_add(encoded) > self.total_bytes {
            return Err(ImageRefusal::TooHeavyTogether);
        }
        Ok(encoded)
    }
}

impl PasteSettings {
    /// Attachments at most in one draft: [`Self::max_draft_images`] plus
    /// [`Self::max_draft_documents`], saturating.
    #[must_use]
    pub fn max_draft_attachments(&self) -> usize {
        self.max_draft_images.saturating_add(self.max_draft_documents.get())
    }

    /// Ceiling of [`Self::max_document_mib`]: base64 of 47 MiB (about 62.7 MiB) plus its JSON
    /// envelope fits the dev server's `MAX_BODY` (64 MiB); 48 would not.
    pub const MAX_DOCUMENT_MIB_MAX: usize = 47;

    /// [`Self::max_document_mib`] in bytes, at most [`Self::MAX_DOCUMENT_MIB_MAX`] MiB.
    #[must_use]
    pub fn max_document_bytes(&self) -> usize {
        self.max_document_mib.get().min(Self::MAX_DOCUMENT_MIB_MAX).saturating_mul(1024 * 1024)
    }

    /// [`Self::max_image_mib`] en octets.
    #[must_use]
    pub fn max_image_bytes(&self) -> usize {
        self.max_image_mib.saturating_mul(1024 * 1024)
    }

    /// [`Self::max_kept_mib`] en octets.
    #[must_use]
    pub fn max_kept_bytes(&self) -> usize {
        self.max_kept_mib.saturating_mul(1024 * 1024)
    }

    /// Les bornes des images montrées à l'agent, en octets et en pixels.
    #[must_use]
    pub fn prompt_limits(&self) -> PromptImageLimits {
        PromptImageLimits {
            max_bytes: self.prompt_image_mib.saturating_mul(1024 * 1024),
            max_side: self.prompt_image_max_side,
            total_bytes: self.prompt_total_mib.saturating_mul(1024 * 1024),
        }
    }
}

impl RenderSettings {
    /// [`Self::timeout_ms`] en [`std::time::Duration`].
    #[must_use]
    pub fn timeout(&self) -> std::time::Duration {
        std::time::Duration::from_millis(self.timeout_ms)
    }

    /// [`Self::probe_budget_ms`] en [`std::time::Duration`].
    #[must_use]
    pub fn probe_budget(&self) -> std::time::Duration {
        std::time::Duration::from_millis(self.probe_budget_ms)
    }

    /// [`Self::memory_mib`] en octets.
    #[must_use]
    pub fn memory_bytes(&self) -> u64 {
        self.memory_mib.saturating_mul(1024 * 1024)
    }

    /// [`Self::max_frame_mib`] en octets, saturé à `usize::MAX` (cibles 32 bits).
    #[must_use]
    pub fn max_frame_bytes(&self) -> usize {
        usize::try_from(self.max_frame_mib).unwrap_or(usize::MAX).saturating_mul(1024 * 1024)
    }

    /// [`Self::max_widget_kib`] en octets.
    #[must_use]
    pub fn max_widget_bytes(&self) -> usize {
        self.max_widget_kib.saturating_mul(1024)
    }
}

/// Auteur des modifications, inscrit dans l'historique du deck.
#[derive(Debug, Clone, PartialEq, Deserialize, Default)]
#[non_exhaustive]
pub struct AuthorSettings {
    /// Recorded name; absent or blank: the system user.
    #[serde(default)]
    pub name: Option<String>,
}

impl AuthorSettings {
    /// Le nom réglé, sinon l'utilisateur du système ; blanc = aucun.
    #[must_use]
    pub fn resolved(&self) -> Option<String> {
        let blank = |s: &String| s.trim().is_empty();
        self.name
            .clone()
            .filter(|n| !blank(n))
            .or_else(|| std::env::var("USER").ok().filter(|n| !blank(n)))
            .or_else(|| std::env::var("USERNAME").ok().filter(|n| !blank(n)))
            .map(|n| n.trim().to_owned())
    }
}

/// Agent token usage, recorded per turn in each deck file.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct UsageSettings {
    /// Records each turn's tokens, model and cost in its deck.
    ///
    /// Off: none recorded nor saved.
    pub store_in_deck: bool,
}

/// Limits on what the agent reads of the deck knowledge base, and on importing documents into it
/// (`[knowledge]`).
///
/// Each value can only lower its ceiling: a larger one counts as the ceiling. Zero is refused at
/// load: no index line, no index byte, no search hit, no sheet cell or no extraction would ever
/// be given.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[non_exhaustive]
pub struct KnowledgeSettings {
    /// Maximum number of files in the agent's knowledge index.
    pub index_entries: NonZeroUsize,
    /// Size limit of the agent's knowledge index, in KiB.
    pub index_kib: NonZeroUsize,
    /// Maximum number of hits one knowledge search returns.
    pub search_hits: NonZeroUsize,
    /// Size limit of the `/brief.md` source text the knowledge index carries, in KiB, before escaping.
    pub brief_kib: NonZeroUsize,
    /// Rows kept per sheet of an imported spreadsheet.
    pub sheet_rows: NonZeroUsize,
    /// Columns kept per sheet of an imported spreadsheet.
    pub sheet_columns: NonZeroUsize,
    /// Time limit of one document extraction worker (ms).
    pub extract_timeout_ms: NonZeroU64,
    /// Memory limit of one document extraction worker (MiB).
    pub extract_memory_mib: NonZeroU64,
}

impl KnowledgeSettings {
    /// Ceiling of [`Self::index_entries`].
    pub const INDEX_ENTRIES_MAX: usize = 1024;
    /// Ceiling of [`Self::index_kib`].
    pub const INDEX_KIB_MAX: usize = 64;
    /// Ceiling of [`Self::search_hits`].
    pub const SEARCH_HITS_MAX: usize = 200;
    /// Ceiling of [`Self::brief_kib`].
    pub const BRIEF_KIB_MAX: usize = 16;
    /// Ceiling of [`Self::sheet_rows`].
    pub const SHEET_ROWS_MAX: usize = 20_000;
    /// Ceiling of [`Self::sheet_columns`].
    pub const SHEET_COLUMNS_MAX: usize = 256;
    /// Ceiling of [`Self::extract_timeout_ms`].
    pub const EXTRACT_TIMEOUT_MS_MAX: u64 = 600_000;
    /// Ceiling of [`Self::extract_memory_mib`].
    pub const EXTRACT_MEMORY_MIB_MAX: u64 = 2048;

    /// [`Self::index_entries`], at most [`Self::INDEX_ENTRIES_MAX`].
    #[must_use]
    pub fn effective_index_entries(&self) -> usize {
        self.index_entries.get().min(Self::INDEX_ENTRIES_MAX)
    }

    /// [`Self::index_kib`], at most [`Self::INDEX_KIB_MAX`].
    #[must_use]
    pub fn effective_index_kib(&self) -> usize {
        self.index_kib.get().min(Self::INDEX_KIB_MAX)
    }

    /// [`Self::search_hits`], at most [`Self::SEARCH_HITS_MAX`].
    #[must_use]
    pub fn effective_search_hits(&self) -> usize {
        self.search_hits.get().min(Self::SEARCH_HITS_MAX)
    }

    /// [`Self::brief_kib`], at most [`Self::BRIEF_KIB_MAX`].
    #[must_use]
    pub fn effective_brief_kib(&self) -> usize {
        self.brief_kib.get().min(Self::BRIEF_KIB_MAX)
    }

    /// [`Self::sheet_rows`], at most [`Self::SHEET_ROWS_MAX`].
    #[must_use]
    pub fn effective_sheet_rows(&self) -> usize {
        self.sheet_rows.get().min(Self::SHEET_ROWS_MAX)
    }

    /// [`Self::sheet_columns`], at most [`Self::SHEET_COLUMNS_MAX`].
    #[must_use]
    pub fn effective_sheet_columns(&self) -> usize {
        self.sheet_columns.get().min(Self::SHEET_COLUMNS_MAX)
    }

    /// [`Self::extract_timeout_ms`], at most [`Self::EXTRACT_TIMEOUT_MS_MAX`].
    #[must_use]
    pub fn effective_extract_timeout_ms(&self) -> u64 {
        self.extract_timeout_ms.get().min(Self::EXTRACT_TIMEOUT_MS_MAX)
    }

    /// [`Self::extract_memory_mib`], at most [`Self::EXTRACT_MEMORY_MIB_MAX`].
    #[must_use]
    pub fn effective_extract_memory_mib(&self) -> u64 {
        self.extract_memory_mib.get().min(Self::EXTRACT_MEMORY_MIB_MAX)
    }
}

/// `oku-slides serve` development server, without authentication.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ServeSettings {
    /// Listen address; outside loopback, the whole network is served.
    pub host: String,
    /// Listen port.
    pub port: u16,
    /// Délai pour recevoir les en-têtes d'une requête (ms) ; au-delà, la
    /// connexion est fermée. Zéro est refusé au chargement (aucune requête
    /// ne passerait).
    pub header_timeout_ms: std::num::NonZeroU64,
    /// Connexions simultanées au plus ; au-delà, une nouvelle connexion est
    /// fermée aussitôt. Zéro est refusé au chargement.
    pub max_connections: std::num::NonZeroUsize,
}

impl ServeSettings {
    /// [`Self::header_timeout_ms`] en [`std::time::Duration`].
    #[must_use]
    pub fn header_timeout(&self) -> std::time::Duration {
        std::time::Duration::from_millis(self.header_timeout_ms.get())
    }
}

/// Language of the app messages.
#[derive(Debug, Clone, PartialEq, Default, Deserialize)]
#[non_exhaustive]
pub struct I18nSettings {
    /// Langue imposée (`fr`, `en`…) ; `None` : celle du système.
    pub locale: Option<String>,
}

/// Apparence de l'interface.
#[derive(Debug, Clone, PartialEq, Default, Deserialize)]
#[non_exhaustive]
pub struct AppearanceSettings {
    /// Schéma imposé (`light`, `dark`) ; `None` : celui du système.
    pub scheme: Option<String>,
}

/// Downloaded models (dictation).
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ModelsSettings {
    /// Dépôt des modèles, sans barre finale.
    pub hub_url: String,
    /// Retries in a row of a busy hub, a cut, a stall or a short body; reset by 1 MiB of progress.
    pub download_retries: u32,
    /// Wait before the first retry (s), multiplied by the retry's rank for the next ones.
    pub download_backoff_secs: u64,
    /// Attente maximale (s) d'une réponse ou d'octets du dépôt avant d'abandonner.
    pub read_timeout_secs: u64,
}

/// Rythmes et seuils de la dictée.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct SttSettings {
    /// Pace of the listening loop (ms); 0 is refused, it would spin the loop (t-1383).
    pub tick_ms: NonZeroU64,
    /// Without any speech for this long (s), listening stops.
    pub nothing_heard_secs: f32,
    /// New preview when the sentence has grown by at least this much (s).
    pub preview_step_secs: f32,
    /// Shorter than this (s), a "sentence" is ignored noise.
    pub min_phrase_secs: f32,
    /// Silence (s) after which the stop countdown is shown.
    pub countdown_after_secs: f32,
    /// Tests and e2e builds only: this WAV file is replayed instead of the microphone.
    ///
    /// Without the `e2e-fakes` feature the setting is refused at load ([`FAKE_MIC`]); tests set
    /// the field in code.
    pub fake_mic: Option<PathBuf>,
    /// e2e builds only: listening hears the lines appended to this file, not the microphone.
    ///
    /// Without the `e2e-fakes` feature the setting is refused at load ([`FAKE_UTTERANCES`]).
    #[cfg(feature = "e2e-fakes")]
    #[serde(default)]
    pub fake_utterances: Option<PathBuf>,
    /// e2e builds only: the read-aloud writes each speech to this file, not the speakers.
    ///
    /// Without the `e2e-fakes` feature the setting is refused at load ([`FAKE_SPEECH`]).
    #[cfg(feature = "e2e-fakes")]
    #[serde(default)]
    pub fake_speech: Option<PathBuf>,
    /// Attente maximale d'une réponse de l'API de dictée (s).
    pub api_timeout_secs: f32,
    /// Splitting of the voice into sentences.
    pub vad: VadSettings,
}

/// Découpage de la voix en phrases.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct VadSettings {
    /// Score à partir duquel une trame est parlée.
    pub threshold: f32,
    /// Trames parlées d'affilée pour ouvrir une phrase.
    pub onset_frames: usize,
    /// Pause qui clôt une phrase (s)…
    pub pause: f32,
    /// …si elle dure déjà au moins ceci (s) ; plus courte, elle attend la suite,
    pub min_phrase: f32,
    /// sauf après une pause plus longue que celle-ci (s).
    pub long_pause: f32,
    /// Audio kept before speech starts (s).
    pub pre_roll: f32,
    /// Audio kept after speech ends (s).
    pub post_roll: f32,
    /// Longueur maximale d'une phrase (s).
    pub max_phrase: f32,
}

impl Settings {
    /// App settings: defaults, the data folder's `config.toml`, environment.
    ///
    /// # Errors
    ///
    /// If `config.toml` or an environment variable is invalid, or if the agents are badly declared.
    pub fn load() -> Result<Self, ConfigError> {
        let env = Self::environment();
        let data = std::env::var_os("OKU_SLIDES_PATHS__DATA").map_or_else(default_data_dir, PathBuf::from);
        let mut settings = Self::from_sources(Some(&data.join("config.toml")), env)?;
        settings.agent.locked = std::env::var_os("OKU_SLIDES_AGENT__SELECTED").is_some();
        Ok(settings)
    }

    /// Variables `OKU_SLIDES_<SECTION>__<CLÉ>`.
    pub(crate) fn environment() -> config::Environment {
        config::Environment::with_prefix("OKU_SLIDES").prefix_separator("_").separator("__").try_parsing(true)
    }

    /// `config.toml` du dossier de données (facultatif, écrit par `set_setting`).
    #[must_use]
    pub fn config_file(&self) -> PathBuf {
        self.paths.data().join("config.toml")
    }

    /// The embedded defaults alone (tests, tools).
    ///
    /// # Errors
    ///
    /// If the embedded defaults cannot be read, which would be a bug.
    pub fn defaults() -> Result<Self, ConfigError> {
        Self::from_sources(None, Self::environment().source(Some(HashMap::new())))
    }

    /// Defaults, then `file` if it exists, then `env`.
    ///
    /// # Errors
    ///
    /// If `file` or `env` is invalid, or if the agents are badly declared.
    pub fn from_sources(file: Option<&Path>, env: config::Environment) -> Result<Self, ConfigError> {
        let mut builder =
            config::Config::builder().add_source(config::File::from_str(DEFAULTS, config::FileFormat::Toml));
        if let Some(path) = file {
            builder = builder.add_source(config::File::from(path).format(config::FileFormat::Toml).required(false));
        }
        let config = builder.clone().add_source(env.clone()).build().context(ConfigSnafu)?;
        let config = match retired_selection(&config) {
            Some(retired) => {
                let default = default_selected()?;
                tracing::warn!(retired, default, "agent.selected names a retired agent: the default agent runs");
                builder
                    .add_source(env)
                    .set_override("agent.selected", default)
                    .context(ConfigSnafu)?
                    .build()
                    .context(ConfigSnafu)?
            }
            None => config,
        };
        // `[agent]` is checked here first: inside `try_deserialize`, config-rs would append
        // " for key `agent`" to the message. A raw shape error is left to `try_deserialize`.
        if let Ok(raw) = config.get::<agent::RawAgentSettings>("agent") {
            raw.check().map_err(|e| config::ConfigError::Message(e.to_string())).context(ConfigSnafu)?;
        }
        refuse_fakes(&config)?;
        config.try_deserialize().context(ConfigSnafu)
    }
}

/// Agent presets Oku Slides no longer ships: `local`, the built-in fallback agent (t-1791).
///
/// Kept while configs from 2026 may still select it; delete with [`retired_selection`] after.
const RETIRED_PRESETS: [&str; 1] = ["local"];

/// The retired preset that `agent.selected` still names, when no preset of that id is declared.
fn retired_selection(config: &config::Config) -> Option<String> {
    let selected = config.get_string("agent.selected").ok()?;
    let declared = config.get_table("agent.presets").is_ok_and(|presets| presets.contains_key(&selected));
    (RETIRED_PRESETS.contains(&selected.as_str()) && !declared).then_some(selected)
}

/// The embedded default `agent.selected`.
fn default_selected() -> Result<String, ConfigError> {
    let defaults = config::Config::builder()
        .add_source(config::File::from_str(DEFAULTS, config::FileFormat::Toml))
        .build()
        .context(ConfigSnafu)?;
    defaults.get_string("agent.selected").context(ConfigSnafu)
}

/// The fake utterance source setting, honoured only by builds with the `e2e-fakes` feature.
pub const FAKE_UTTERANCES: &str = "stt.fake_utterances";

/// The fake voice setting, honoured only by builds with the `e2e-fakes` feature.
pub const FAKE_SPEECH: &str = "stt.fake_speech";

/// The fake microphone setting, honoured only by builds with the `e2e-fakes` feature.
pub const FAKE_MIC: &str = "stt.fake_mic";

/// Refuses e2e fakes in a build without them: a file must never stand in for the microphone.
fn refuse_fakes(config: &config::Config) -> Result<(), ConfigError> {
    if cfg!(feature = "e2e-fakes") {
        return Ok(());
    }
    let Some(key) =
        [FAKE_MIC, FAKE_UTTERANCES, FAKE_SPEECH].into_iter().find(|k| config.get::<config::Value>(k).is_ok())
    else {
        return Ok(());
    };
    let message = format!("{key} needs a build with the e2e-fakes feature");
    Err(config::ConfigError::Message(message)).context(ConfigSnafu)
}

impl PathSettings {
    /// Dossier de données de l'app.
    pub fn data(&self) -> PathBuf {
        self.data.clone().unwrap_or_else(default_data_dir)
    }

    /// Modèles de dictée : un modèle n'est téléchargé qu'une fois pour l'app
    /// et le serveur de développement.
    #[must_use]
    pub fn models(&self) -> PathBuf {
        self.models.clone().unwrap_or_else(|| self.data().join("models"))
    }

    /// Packs de widgets de l'utilisateur.
    #[must_use]
    pub fn widgets(&self) -> PathBuf {
        self.widgets.clone().unwrap_or_else(|| self.data().join("widgets"))
    }

    /// Packs de layouts de l'utilisateur.
    #[must_use]
    pub fn layouts(&self) -> PathBuf {
        self.layouts.clone().unwrap_or_else(|| self.data().join("layouts"))
    }

    /// Thèmes de l'utilisateur.
    #[must_use]
    pub fn themes(&self) -> PathBuf {
        self.themes.clone().unwrap_or_else(|| self.data().join("themes"))
    }

    /// Agent instruction overrides (`agent.md`, `deck.md` …), read at each agent session's start.
    #[must_use]
    pub fn instructions(&self) -> PathBuf {
        self.instructions.clone().unwrap_or_else(|| self.data().join("instructions"))
    }

    /// The versions whose guides the user approved (`guide-approvals.json`).
    #[must_use]
    pub fn guide_approvals(&self) -> PathBuf {
        self.data().join("guide-approvals.json")
    }

    /// The knowledge files the user approved, by content hash (`knowledge-approvals.json`).
    #[must_use]
    pub fn knowledge_approvals(&self) -> PathBuf {
        self.data().join("knowledge-approvals.json")
    }

    /// Decks enregistrés d'eux-mêmes : `Documents/Oku Slides` par défaut.
    #[must_use]
    pub fn decks(&self) -> PathBuf {
        self.decks.clone().unwrap_or_else(|| home_dir().join("Documents").join("Oku Slides"))
    }
}

/// Dossier personnel de l'utilisateur ; vide s'il est inconnu.
fn home_dir() -> PathBuf {
    std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")).map(PathBuf::from).unwrap_or_default()
}

/// Dossier de données de la plateforme pour [`APP_ID`].
fn default_data_dir() -> PathBuf {
    let home = home_dir();
    let base = if cfg!(target_os = "macos") {
        home.join("Library/Application Support")
    } else if cfg!(windows) {
        std::env::var_os("APPDATA").map_or_else(|| home.join("AppData/Roaming"), PathBuf::from)
    } else {
        std::env::var_os("XDG_DATA_HOME").map_or_else(|| home.join(".local/share"), PathBuf::from)
    };
    base.join(APP_ID)
}

#[cfg(test)]
#[path = "config_tests.rs"]
mod config_tests;
