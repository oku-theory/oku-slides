//! Erreurs des outils MCP, dites à l'agent dans la langue de l'utilisateur.
//!
//! Toutes les réponses d'erreur des outils passent par [`Tools::fail_with`] : l'erreur complète
//! (cause, chemins, message de l'hôte) va au journal, l'agent reçoit le texte Fluent, qui ne
//! reprend que des arguments sûrs (nom d'outil, clé de réglage, nom d'action, reproche de serde
//! aux arguments de l'agent). Une erreur de la session est dite par [`say_to_agent`] : un fichier
//! illisible ou impossible à écrire, sans son chemin ; un asset ou un pack inconnu, avec le renvoi
//! (images collées, outil `packs`) que l'interface ne montre pas.

use oku_slides_data::strip_controls;
use oku_slides_i18n::{Localize, Localizer};
use oku_slides_session::{SessionError, SessionErrorKind};
use rust_mcp_sdk::schema::CallToolResult;
use snafu::{Backtrace, Snafu};

use crate::error::say_session;
use crate::tools::{Tools, fail};

/// Un appel d'outil refusé ou échoué.
#[derive(Debug, Snafu)]
#[snafu(visibility(pub(crate)))]
pub(crate) enum ToolError {
    #[snafu(display("invalid arguments"))]
    Arguments { source: serde_json::Error, backtrace: Backtrace },
    #[snafu(display("unknown tool {name}"))]
    UnknownTool { name: String, backtrace: Backtrace },
    #[snafu(display("not a pack id"))]
    PackId { source: uuid::Error, backtrace: Backtrace },
    #[snafu(display("the session refused the call"))]
    Session { source: SessionError, backtrace: Backtrace },
    #[snafu(display("the task of the tool failed"))]
    Task { source: tokio::task::JoinError, backtrace: Backtrace },
    #[snafu(display("denied by user"))]
    Denied { backtrace: Backtrace },
    #[snafu(display("no turn in progress: {tool} is only shown during a turn"))]
    NoTurn { tool: &'static str, backtrace: Backtrace },
    #[snafu(display("the turn of this call is over: nothing was shown"))]
    TurnOver { backtrace: Backtrace },
    #[snafu(display("no turn to attach this box to: nothing was shown"))]
    NoBoxTurn { backtrace: Backtrace },
    #[snafu(display("file already open in another tab"))]
    OpenElsewhere { backtrace: Backtrace },
    #[snafu(display("no file yet: give an absolute path"))]
    NoFile { backtrace: Backtrace },
    #[snafu(display("path must be absolute: {path}"))]
    PathRelative { path: String, backtrace: Backtrace },
    #[snafu(display("path must not contain '..': {path}"))]
    PathParent { path: String, backtrace: Backtrace },
    #[snafu(display("{key} cannot be changed by the agent"))]
    SettingLocked { key: String, backtrace: Backtrace },
    #[snafu(display("cannot change {key}: {message}"))]
    Setting { key: String, message: String, backtrace: Backtrace },
    #[snafu(display("rewrite answer without text"))]
    RewriteText { backtrace: Backtrace },
    #[snafu(display("invalid paragraphs"))]
    Paragraphs { source: serde_json::Error, backtrace: Backtrace },
    #[snafu(display("unexpected action {action}"))]
    UnexpectedAction { action: String, backtrace: Backtrace },
    #[snafu(display("the tab did not open the history in time"))]
    HistoryNotOpened { backtrace: Backtrace },
    #[snafu(display("the deck pins no pack"))]
    NoPack { backtrace: Backtrace },
    #[snafu(display("slide_doctor outside a turn, or its calls for this turn are used"))]
    DoctorLimit { backtrace: Backtrace },
    #[snafu(display("the turn already opened, showed or moved a tab"))]
    TabLimit { backtrace: Backtrace },
    #[snafu(display("a tab opens, shows or moves only during a turn"))]
    TabNoTurn { backtrace: Backtrace },
    #[snafu(display("this turn continues in the tab it opened or showed"))]
    ContinueInOtherTab { backtrace: Backtrace },
    #[snafu(display("history seek needs an index"))]
    HistoryIndex { backtrace: Backtrace },
    #[snafu(display("unknown locale"))]
    UnknownLocale { backtrace: Backtrace },
    #[snafu(display("empty interface change"))]
    EmptyInterface { backtrace: Backtrace },
    #[snafu(display("{field} outside {min}..={max} px"))]
    LayoutRange { field: &'static str, min: u32, max: u32, backtrace: Backtrace },
    #[snafu(display("{field} below {min} px"))]
    LayoutMin { field: &'static str, min: u32, backtrace: Backtrace },
    #[snafu(display("the tab is not the one shown in its window"))]
    NotShown { backtrace: Backtrace },
    #[snafu(display("the tab's page does not present"))]
    NotPresenting { backtrace: Backtrace },
    #[snafu(display("present show needs the id of a slide of the deck"))]
    PresentSlide { backtrace: Backtrace },
    #[snafu(display("undo_turn cannot undo the turn it runs in"))]
    UndoOpenTurn { backtrace: Backtrace },
    #[snafu(display("the theme picker opens in deck mode only"))]
    ThemesDeckMode { backtrace: Backtrace },
    #[snafu(display("the deck packs panel opens in deck mode only"))]
    PacksDeckMode { backtrace: Backtrace },
    #[snafu(display("this tab's usage belongs to no deck"))]
    UsageNoDeck { backtrace: Backtrace },
    #[snafu(display("invalid usage date range"))]
    UsageBadRange { source: oku_slides_core::UsageRangeError, backtrace: Backtrace },
    /// Refus d'un pack ajouté ou retiré : l'op refusée se dit elle-même, sans son rang.
    #[snafu(display("the session refused the pack change"))]
    PackChange { source: SessionError, backtrace: Backtrace },
    /// Mis en boîte : `HubError` grossirait toutes les réponses d'erreur des outils.
    #[snafu(display("the surface hub refused the call"))]
    Hub { source: Box<crate::HubError>, backtrace: Backtrace },
    #[snafu(display("nothing to change in the dictation"))]
    EmptyDictationChange { backtrace: Backtrace },
    #[snafu(display("nothing to change in the read-aloud"))]
    EmptySpeechChange { backtrace: Backtrace },
    /// Mis en boîte : un refus du port de la dictée ou de l'agent, dit par sa propre sorte.
    #[snafu(display("the voice port refused the call"))]
    Voice { source: Box<crate::VoiceError>, backtrace: Backtrace },
    /// The host's app port refused: no updater here, closing, or no offer.
    #[snafu(display("the app refused the call"))]
    App { source: oku_slides_session::agent::AppRefusal, backtrace: Backtrace },
    #[snafu(display("this turn already ends with quitting or installing"))]
    AfterTurnTaken { backtrace: Backtrace },
    #[snafu(display("the packs panel offers no such update for this pack"))]
    NoPackUpdate { backtrace: Backtrace },
    #[snafu(display("unknown catalog component {name}"))]
    A2uiUnknown { name: String, known: String, backtrace: Backtrace },
    #[snafu(display("{name} is shown by {tool}, not render"))]
    A2uiElsewhere { name: String, tool: &'static str, backtrace: Backtrace },
    #[snafu(display("{name} is reserved to the host"))]
    A2uiHostOnly { name: String, backtrace: Backtrace },
    #[snafu(display("the playbook reference could not be built"))]
    Playbook { source: &'static oku_slides_a2ui::PlaybookError, backtrace: Backtrace },
    #[snafu(display("an import reads a .pptx file"))]
    ImportExtension { backtrace: Backtrace },
    #[snafu(display("a hi-fi import takes no pack or theme"))]
    ImportHifiTarget { backtrace: Backtrace },
    #[snafu(display("{count} tabs hold unsaved work: not quitting"))]
    QuitUnsaved { count: usize, backtrace: Backtrace },
    #[snafu(display("the last window does not close; quit instead"))]
    LastWindow { backtrace: Backtrace },
    #[snafu(display("reorder needs the tab's new index"))]
    TabIndex { backtrace: Backtrace },
    #[snafu(display("only reorder and move take an index, and only move a window"))]
    TabUnused { backtrace: Backtrace },
    /// The host's workspace refused a change of its tabs or windows.
    #[snafu(display("the workspace refused the call"))]
    Workspace { source: oku_slides_session::agent::WorkspaceRefusal, backtrace: Backtrace },
    #[snafu(display("response not serializable"))]
    Response { source: serde_json::Error, backtrace: Backtrace },
    #[snafu(display("no data has the id {data}"))]
    DataUnknown { data: String, backtrace: Backtrace },
    /// The photo bank refused or failed: told by kind, never with the service's own words.
    #[snafu(display("the photo bank refused the call"))]
    Photo {
        #[snafu(source(from(crate::PhotoError, Box::new)))]
        source: Box<crate::PhotoError>,
        backtrace: Backtrace,
    },
}

impl Localize for ToolError {
    fn localize(&self, l: &Localizer) -> String {
        use ToolError::{
            A2uiElsewhere, A2uiHostOnly, A2uiUnknown, AfterTurnTaken, App, Arguments, ContinueInOtherTab, DataUnknown,
            Denied, DoctorLimit, EmptyDictationChange, EmptyInterface, EmptySpeechChange, HistoryIndex,
            HistoryNotOpened, Hub, ImportExtension, ImportHifiTarget, LastWindow, LayoutMin, LayoutRange, NoBoxTurn,
            NoFile, NoPack, NoPackUpdate, NoTurn, NotPresenting, NotShown, OpenElsewhere, PackChange, PackId,
            PacksDeckMode, Paragraphs, PathParent, PathRelative, Photo, Playbook, PresentSlide, QuitUnsaved, Response,
            RewriteText, Session, Setting, SettingLocked, TabIndex, TabLimit, TabNoTurn, TabUnused, Task,
            ThemesDeckMode, TurnOver, UndoOpenTurn, UnexpectedAction, UnknownLocale, UnknownTool, UsageBadRange,
            UsageNoDeck, Voice, Workspace,
        };
        match self {
            Arguments { source, .. } => {
                l.tr_with("agent-error-arguments", &[("detail", argument_detail(source).into())])
            }
            UnknownTool { name, .. } => l.tr_with("agent-error-unknown-tool", &[("name", name.as_str().into())]),
            PackId { .. } => l.tr("agent-error-pack-id"),
            Session { source, .. } => say_to_agent(source, l),
            Task { .. } | Playbook { .. } => l.tr("agent-tool-failed"),
            Denied { .. } => l.tr("agent-error-denied"),
            NoTurn { tool, .. } => l.tr_with("agent-error-no-turn", &[("tool", (*tool).into())]),
            TurnOver { .. } => l.tr("agent-error-turn-over"),
            NoBoxTurn { .. } => l.tr("agent-error-no-box-turn"),
            OpenElsewhere { .. } => l.tr("agent-open-elsewhere"),
            NoFile { .. } => l.tr("agent-error-no-file"),
            PathRelative { .. } => l.tr("agent-error-path-relative"),
            PathParent { .. } => l.tr("agent-error-path-parent"),
            SettingLocked { key, .. } => l.tr_with("agent-error-setting-locked", &[("key", key.as_str().into())]),
            Setting { key, .. } => l.tr_with("agent-error-setting", &[("key", key.as_str().into())]),
            RewriteText { .. } => l.tr("agent-error-rewrite-text"),
            Paragraphs { .. } => l.tr("agent-error-paragraphs"),
            UnexpectedAction { action, .. } => {
                l.tr_with("agent-error-unexpected-action", &[("action", action.as_str().into())])
            }
            HistoryNotOpened { .. } => l.tr("agent-error-history-not-opened"),
            NoPack { .. } => l.tr("agent-error-no-pack"),
            TabLimit { .. } => l.tr("agent-error-tab-limit"),
            DoctorLimit { .. } => l.tr("agent-error-doctor-limit"),
            TabNoTurn { .. } => l.tr("agent-error-tab-no-turn"),
            ContinueInOtherTab { .. } => l.tr("agent-error-continue-in-other-tab"),
            HistoryIndex { .. } => l.tr("agent-error-history-index"),
            UnknownLocale { .. } => l.tr("agent-error-locale"),
            EmptyInterface { .. } => l.tr("agent-error-empty-interface"),
            LayoutRange { field, min, max, .. } => l.tr_with(
                "agent-error-layout-range",
                &[("field", (*field).into()), ("min", (*min).into()), ("max", (*max).into())],
            ),
            LayoutMin { field, min, .. } => {
                l.tr_with("agent-error-layout-min", &[("field", (*field).into()), ("min", (*min).into())])
            }
            NotShown { .. } => l.tr("agent-error-not-shown"),
            NotPresenting { .. } => l.tr("agent-error-not-presenting"),
            PresentSlide { .. } => l.tr("agent-error-present-slide"),
            UndoOpenTurn { .. } => l.tr("agent-error-undo-open-turn"),
            ThemesDeckMode { .. } => l.tr("agent-error-themes-deck-mode"),
            PacksDeckMode { .. } => l.tr("agent-error-packs-deck-mode"),
            UsageNoDeck { .. } => l.tr("agent-error-usage-no-deck"),
            // The agent's own dates, told back by core in the user's language.
            UsageBadRange { source, .. } => source.localize(l),
            PackChange { source, .. } => match source.transaction() {
                Some(refused) => refused.op_error().localize(l),
                None => say_to_agent(source, l),
            },
            // The agent reads a pack held by another tab without that tab's title; the hub's other
            // texts stay as the cards say them.
            Hub { source, .. } => match source.session() {
                Some(refused) if refused.kind() == SessionErrorKind::PackOpenInTab => say_to_agent(refused, l),
                _ => source.localize(l),
            },
            EmptyDictationChange { .. } => l.tr("agent-error-empty-dictation"),
            EmptySpeechChange { .. } => l.tr("agent-error-empty-speech"),
            Voice { source, .. } => source.localize(l),
            App { source, .. } => source.localize(l),
            AfterTurnTaken { .. } => l.tr("agent-error-after-turn-taken"),
            NoPackUpdate { .. } => l.tr("agent-error-no-pack-update"),
            A2uiUnknown { name, known, .. } => l.tr_with(
                "agent-error-a2ui-unknown",
                &[("name", name.as_str().into()), ("known", known.as_str().into())],
            ),
            A2uiElsewhere { name, tool, .. } => {
                l.tr_with("agent-error-a2ui-elsewhere", &[("name", name.as_str().into()), ("tool", (*tool).into())])
            }
            A2uiHostOnly { name, .. } => l.tr_with("agent-error-a2ui-host-only", &[("name", name.as_str().into())]),
            ImportExtension { .. } => l.tr("agent-error-import-extension"),
            ImportHifiTarget { .. } => l.tr("agent-error-import-hifi-target"),
            // A count, never the tabs' titles.
            QuitUnsaved { count, .. } => l.tr_with("agent-error-quit-unsaved", &[("count", (*count).into())]),
            LastWindow { .. } => l.tr("agent-error-window-last"),
            TabIndex { .. } => l.tr("agent-error-tab-index"),
            TabUnused { .. } => l.tr("agent-error-tab-unused"),
            // A failed import or build is told as the session's own error, without its path.
            Workspace { source, .. } => match source.session_error() {
                Some(refused) => say_to_agent(refused, l),
                None => source.localize(l),
            },
            Response { .. } => l.tr("session-response"),
            DataUnknown { data, .. } => l.tr_with("mcp-data-unknown", &[("data", strip_controls(data).into())]),
            Photo { source, .. } => l.tr(photo_key(source)),
        }
    }
}

/// The Fluent key telling the agent why the photo bank said no.
fn photo_key(e: &crate::PhotoError) -> &'static str {
    use crate::PhotoError::{
        BadId, Client, EmptyQuery, LicenseNotAllowed, Malformed, Mismatch, Network, Status, TooLarge,
    };
    match e {
        EmptyQuery { .. } => "mcp-photo-empty-query",
        BadId { .. } => "mcp-photo-bad-id",
        TooLarge { .. } => "mcp-photo-too-large",
        LicenseNotAllowed { .. } => "mcp-photo-license",
        Network { .. } | Status { .. } | Malformed { .. } | Mismatch { .. } | Client { .. } => "mcp-photo-unavailable",
    }
}

/// A session error told to the agent; the hub's cards use `say_session` alone.
///
/// An unknown asset comes from the agent or from a paste between tabs: the session tells the
/// user, the agent learns here to give the id of a pasted image (t-1171). A pack edited in another
/// tab is told without that tab's title: the agent never reads another tab's title.
fn say_to_agent(e: &SessionError, l: &Localizer) -> String {
    match e.kind() {
        SessionErrorKind::UnknownAsset => l.tr("agent-error-asset-unknown"),
        // L'agent a donné un id qu'aucun pack ne porte : `packs` les liste.
        SessionErrorKind::UnknownPack => l.tr("agent-error-pack-id"),
        SessionErrorKind::PackOpenInTab => l.tr("agent-error-pack-open-in-tab"),
        _ => say_session(e, l),
    }
}

/// Ce que serde reproche aux arguments (champ manquant ou inconnu, type attendu, valeur de
/// l'agent), sans position : l'agent corrige son appel. Les arguments viennent de l'agent ;
/// le message ne contient ni chemin ni état de l'hôte.
fn argument_detail(e: &serde_json::Error) -> String {
    let message = e.to_string();
    let suffix = format!(" at line {} column {}", e.line(), e.column());
    match message.strip_suffix(&suffix) {
        Some(detail) => detail.to_owned(),
        None => message,
    }
}

impl Tools {
    /// La réponse d'erreur de `e` : journalisée en entier, dite à l'agent dans la langue de
    /// l'utilisateur.
    pub(crate) fn fail_with(&self, e: &ToolError) -> CallToolResult {
        tracing::info!(error = %snafu::Report::from_error(e), "outil de l'agent refusé");
        fail(e.localize(&self.localizer.current()))
    }

    /// [`Tools::fail_with`] for an error that may quote the user's data: its text goes in
    /// `{untrusted: true, error}`.
    pub(crate) fn fail_untrusted(&self, e: &ToolError) -> CallToolResult {
        tracing::info!(error = %snafu::Report::from_error(e), "outil de l'agent refusé");
        fail(serde_json::json!({ "untrusted": true, "error": e.localize(&self.localizer.current()) }).to_string())
    }
}

#[cfg(test)]
#[path = "tool_error_tests.rs"]
mod tool_error_tests;
