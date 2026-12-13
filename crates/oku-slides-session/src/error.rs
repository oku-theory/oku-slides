//! Erreurs de la session : fichiers, rendu, opérations refusées, requêtes
//! impossibles dans l'état courant.

use std::path::PathBuf;

use oku_slides_i18n::{Localize, Localizer};
use oku_slides_platform::storage::StorageError;
use snafu::{Backtrace, IntoError, Snafu};

use crate::agent::bounds::label;
pub use crate::error_kind::SessionErrorKind;
use crate::request_cap::MIB;

/// Une requête de l'interface qui n'a pas abouti. La session est intacte.
///
/// Elle enveloppe les erreurs des autres crates : boîte, pour que les
/// `Result` de la session restent petits.
#[derive(Debug, Snafu)]
pub struct SessionError(Box<SessionInner>);

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(crate)))]
pub(crate) enum SessionInner {
    #[snafu(display("cannot read {}", path.display()))]
    Read { path: PathBuf, source: StorageError, backtrace: Backtrace },
    #[snafu(display("cannot write {}", path.display()))]
    Write { path: PathBuf, source: StorageError, backtrace: Backtrace },
    #[snafu(display("the data base store is unavailable"))]
    Bases { source: oku_slides_platform::bases::BaseStoreError, backtrace: Backtrace },
    #[snafu(display("this PDF was not created by Oku Slides: it cannot be edited"))]
    NotOkuSlides { backtrace: Backtrace },
    #[snafu(display("unreadable PDF"))]
    Pdf { source: oku_slides_pdf::PdfError, backtrace: Backtrace },
    #[snafu(display("unreadable sources"))]
    Sources { source: oku_slides_core::SourcesError, backtrace: Backtrace },
    #[snafu(display("invalid deck JSON"))]
    DeckJson { source: serde_json::Error, backtrace: Backtrace },
    #[snafu(display("transaction refused"))]
    Op { source: oku_slides_core::TransactionError, backtrace: Backtrace },
    #[snafu(display("batch refused before it applies"))]
    Prepare { source: oku_slides_core::OpError, backtrace: Backtrace },
    #[snafu(display("rendering failed"))]
    Render { source: oku_slides_render::RenderError, backtrace: Backtrace },
    #[snafu(display("widgets unavailable"))]
    Registry { source: oku_slides_render::RegistryError, backtrace: Backtrace },
    #[snafu(display("rendering unavailable"))]
    NotRendered { backtrace: Backtrace },
    #[snafu(display("no file: choose where to save"))]
    NoPath { backtrace: Backtrace },
    #[snafu(display("slide not found: {}", label(id)))]
    NoSlide { id: String, backtrace: Backtrace },
    #[snafu(display("not a chart: {}", label(id)))]
    NoChart { id: String, backtrace: Backtrace },
    #[snafu(display("not a table: {}", label(id)))]
    NoTable { id: String, backtrace: Backtrace },
    #[snafu(display("chart conversion failed"))]
    Chart { source: oku_slides_chart::ChartError, backtrace: Backtrace },
    #[snafu(display("chart {} cannot change type: its data is shown elsewhere and lacks columns", label(id)))]
    ChartKindShared { id: String, backtrace: Backtrace },
    #[snafu(display("built-in pack {id} cannot be deleted"))]
    BuiltinPack { id: String, backtrace: Backtrace },
    /// The library already follows this built-in pack, or the user kept their version (t-2162).
    #[snafu(display("the library is not behind the built-in pack {pack}"))]
    BuiltinNotAhead { pack: String, backtrace: Backtrace },
    #[snafu(display("no folder for the user {kind} library"))]
    NoLibraryDir { kind: &'static str, backtrace: Backtrace },
    #[snafu(display("pack not found: {id}"))]
    UnknownPack { id: uuid::Uuid, backtrace: Backtrace },
    #[snafu(display("version {version} of pack {id} not found"))]
    PackVersionMissing { id: uuid::Uuid, version: oku_slides_core::PackVersion, backtrace: Backtrace },
    #[snafu(display("pack {} is not in the library yet", label(pack)))]
    PackNotInstalled { pack: String, backtrace: Backtrace },
    #[snafu(display("this deck does not hold the version of {} to add", label(pack)))]
    NotHeld { pack: String, backtrace: Backtrace },
    #[snafu(display("theme {} extends {}, which is not in the library", label(theme), label(parent)))]
    ReceivedParentMissing { theme: String, parent: String, backtrace: Backtrace },
    #[snafu(display("invalid manifest for pack {id}"))]
    PackJson { id: uuid::Uuid, source: serde_json::Error, backtrace: Backtrace },
    #[snafu(display("invalid manifest for pack {id}"))]
    PackManifest { id: uuid::Uuid, source: oku_slides_core::PackManifestError, backtrace: Backtrace },
    #[snafu(display("invalid component tokens for pack {id}"))]
    PackTokens { id: uuid::Uuid, source: oku_slides_core::TokenEntryError, backtrace: Backtrace },
    #[snafu(display("manifest of pack {found} given for pack {id}"))]
    PackIdMismatch { id: uuid::Uuid, found: uuid::Uuid, backtrace: Backtrace },
    #[snafu(display("{id} belongs to its deck only and never enters the library"))]
    DeckOnly { id: uuid::Uuid, backtrace: Backtrace },
    /// Pack intégré, du deck seul, ou version absente de la bibliothèque.
    #[snafu(display("the deck's version of pack {pack} cannot become the current one"))]
    PackNotMakeCurrent { pack: String, backtrace: Backtrace },
    #[snafu(display("the deck already uses the current version of pack {pack}"))]
    PackAlreadyCurrent { pack: String, backtrace: Backtrace },
    #[snafu(display("theme {theme} is not older than the current version"))]
    ThemeNotOutdated { theme: String, backtrace: Backtrace },
    #[snafu(display("namespace {namespace} already belongs to pack {owner}"))]
    NamespaceTaken { namespace: String, owner: String, backtrace: Backtrace },
    #[snafu(display("namespace {namespace} is reserved to a deck's own pack"))]
    NamespaceReserved { namespace: String, backtrace: Backtrace },
    #[snafu(display("pack {id} keeps its namespace {expected}, not {found}"))]
    NamespaceChanged { id: uuid::Uuid, expected: String, found: String, backtrace: Backtrace },
    #[snafu(display("pack {id} is not a {found} pack"))]
    PackKindChanged { id: uuid::Uuid, found: String, backtrace: Backtrace },
    #[snafu(display("no pack named {namespace} in the library"))]
    UnknownNamespace { namespace: String, backtrace: Backtrace },
    #[snafu(display("the deck pins no widget pack {namespace}"))]
    NotPinned { namespace: String, backtrace: Backtrace },
    #[snafu(display("packs require each other in a loop: {chain}"))]
    RequiresCycle { chain: String, backtrace: Backtrace },
    #[snafu(display("embedded pack {namespace} does not match its pin"))]
    PackPinMismatch { namespace: String, backtrace: Backtrace },
    #[snafu(display("PowerPoint import failed"))]
    Import { source: crate::import::ImportError, backtrace: Backtrace },
    #[snafu(display("import tuning refused"))]
    Tune { source: crate::import::TuneError, backtrace: Backtrace },
    #[snafu(display("finish editing the pack first"))]
    EditingPack { backtrace: Backtrace },
    #[snafu(display("this tab edits a pack: close it to finish"))]
    InPackTab { backtrace: Backtrace },
    #[snafu(display("pack {pack} is being edited in tab {tab}"))]
    PackOpenInTab { pack: String, tab: String, backtrace: Backtrace },
    #[snafu(display("this step changes pack {pack}, edited in tab {tab}"))]
    UndoInPackTab { pack: String, tab: String, backtrace: Backtrace },
    #[snafu(display("pack {pack} no longer matches what the deck embeds"))]
    DeckPackMismatch { pack: String, backtrace: Backtrace },
    #[snafu(display("a refused undo or redo could not be taken back"))]
    UndoCompensationFailed { backtrace: Backtrace },
    #[snafu(display("theme {theme} is being edited in tab {tab}"))]
    ThemeOpenInTab { theme: String, tab: String, backtrace: Backtrace },
    #[snafu(display("the deck or the offered pack version changed meanwhile"))]
    PackOfferExpired { backtrace: Backtrace },
    #[snafu(display("the pack tab could not be prepared"))]
    PackTabNotFresh { backtrace: Backtrace },
    #[snafu(display("this pack can only be saved by the tab that edits it"))]
    LeaseMissing { backtrace: Backtrace },
    #[snafu(display("no pack is being edited"))]
    NotEditingPack { backtrace: Backtrace },
    #[snafu(display("in pack mode, slides cannot be added, removed, moved or change their widget"))]
    PackModeSlides { backtrace: Backtrace },
    #[snafu(display("in pack mode, the widget preview slides are read-only"))]
    PackModePreview { backtrace: Backtrace },
    #[snafu(display("this request does not fit a {} tab", kind.as_str()))]
    WrongDocument { kind: crate::DocumentKind, backtrace: Backtrace },
    #[snafu(display("a preview takes no knowledge op"))]
    KnowledgeOpsInPreview { backtrace: Backtrace },
    #[snafu(display("knowledge file {} awaits approval: replace it whole, delete it, or leave it", label(path)))]
    KnowledgeChangeAwaiting { path: String, backtrace: Backtrace },
    #[snafu(display("no knowledge file at {}", label(path)))]
    KnowledgeNotFound { path: String, backtrace: Backtrace },
    #[snafu(display("knowledge file {} awaits approval", label(path)))]
    KnowledgeAwaiting { path: String, backtrace: Backtrace },
    #[snafu(display("invalid knowledge path {}: {reason}", label(path)))]
    KnowledgePathInvalid { path: String, reason: oku_slides_core::PathReason, backtrace: Backtrace },
    #[snafu(display("invalid knowledge folder {}", label(dir)))]
    KnowledgeDirInvalid { dir: String, backtrace: Backtrace },
    #[snafu(display("a knowledge search needs 1 to {max} characters"))]
    KnowledgeQueryInvalid { max: usize, backtrace: Backtrace },
    #[snafu(display("no knowledge file has the id {}", label(id)))]
    KnowledgeIdNotFound { id: String, backtrace: Backtrace },
    #[snafu(display("knowledge file {} changed since it was shown", label(path)))]
    KnowledgeChanged { path: String, backtrace: Backtrace },
    #[snafu(display("knowledge file {} is too large to approve", label(path)))]
    KnowledgeTooLargeToApprove { path: String, backtrace: Backtrace },
    #[snafu(display("a knowledge approval names a file twice or too many files"))]
    KnowledgeApprovalInvalid { backtrace: Backtrace },
    #[snafu(display("the knowledge image {} is not available", label(asset)))]
    KnowledgeAssetUnavailable { asset: String, backtrace: Backtrace },
    #[snafu(display("unknown host setting: {}", label(key)))]
    HostKey { key: String, backtrace: Backtrace },
    #[snafu(display("the response could not be written as JSON"))]
    Response { source: serde_json::Error, backtrace: Backtrace },
    #[snafu(display("invalid surface: {reason}"))]
    AgentForm { reason: crate::agent::AgentFormReason, backtrace: Backtrace },
    #[snafu(display("an op cites asset {} that is neither in the deck nor pasted", label(asset)))]
    UnknownAsset { asset: String, backtrace: Backtrace },
    #[snafu(display("this addition would pass the sources budget of {limit_mib} MiB"))]
    SourcesOverBudget { limit_mib: u64, backtrace: Backtrace },
    #[snafu(display("the replica is near its cap of {max_mib} MiB"))]
    ReplicaFull { max_mib: u64, backtrace: Backtrace },
    #[snafu(display("data {data} changed while its base was read"))]
    BaseStale { data: String, backtrace: Backtrace },
    #[snafu(display("view {} cannot follow a column change of its data", label(view)))]
    ViewUnfollowed { view: String, backtrace: Backtrace },
    #[snafu(display("a row color names a row the chart's data lacks"))]
    RowColorUnknownRow { backtrace: Backtrace },
    #[snafu(display("a waterfall has no such kind of bar"))]
    WaterfallKindUnknown { backtrace: Backtrace },
    #[snafu(display("query data {data} has no result yet"))]
    QueryNoResult { data: String, backtrace: Backtrace },
    #[snafu(display("query data {data} has no result to paste"))]
    QueryPasteNoResult { data: String, backtrace: Backtrace },
    #[snafu(display("query data {data} has no result to read"))]
    QueryReadNoResult { data: String, backtrace: Backtrace },
    #[snafu(display("the query reads {name}, whose result is not ready"))]
    QueryInputPending { name: String, backtrace: Backtrace },
    #[snafu(display("attachment refused: {reason:?}"))]
    Paste { reason: crate::agent::PasteReason, backtrace: Backtrace },
    #[snafu(display("{} is neither slide {} nor one of its elements", label(owner), label(slide)))]
    UnknownOwner { slide: String, owner: String, backtrace: Backtrace },
    #[snafu(display("{} has no text field {}", label(owner), label(field)))]
    UnknownField { owner: String, field: String, backtrace: Backtrace },
    #[snafu(display("name a text field of {}", label(owner)))]
    FieldNeeded { owner: String, backtrace: Backtrace },
    /// The id comes from a request: cleaned and clipped for the logs, as below.
    #[snafu(display("tab not found: {}", label(id)))]
    UnknownTab { id: String, backtrace: Backtrace },
    #[snafu(display("window not found: {}", crate::agent::bounds::label(label)))]
    UnknownWindow { label: String, backtrace: Backtrace },
    #[snafu(display("the agent window may not send {op}"))]
    AgentWindowForbidden { op: String, backtrace: Backtrace },
    #[snafu(display("only one presentation can be open here"))]
    SingleDocument { backtrace: Backtrace },
    #[snafu(display("{title} has unsaved changes"))]
    Unsaved { title: String, backtrace: Backtrace },
    #[snafu(display("cannot merge another presentation"))]
    MergeUnrelated { source: oku_slides_core::SourcesError, backtrace: Backtrace },
    #[snafu(display("the history is not open"))]
    HistoryNotOpen { backtrace: Backtrace },
    #[snafu(display("close the history first"))]
    InHistory { backtrace: Backtrace },
    #[snafu(display("a file already exists at {}", path.display()))]
    TargetExists { path: PathBuf, backtrace: Backtrace },
    #[snafu(display("the help is read-only"))]
    ReadOnly { backtrace: Backtrace },
    #[snafu(display("this tab cannot present: {reason:?}"))]
    CannotPresent { reason: crate::PresentRefusal, backtrace: Backtrace },
    #[snafu(display("this tab is not the help"))]
    NotHelp { backtrace: Backtrace },
    #[snafu(display("this tab has no resume folder for the agent's working folder"))]
    NoWorkDir { backtrace: Backtrace },
    #[snafu(display("agent turn {turn} is no longer the last change"))]
    TurnNotOnTop { turn: u32, backtrace: Backtrace },
    #[snafu(display("unknown theme: {}", label(theme)))]
    UnknownTheme { theme: String, backtrace: Backtrace },
    #[snafu(display("themes extend each other in a loop: {chain}"))]
    ThemeCycle { chain: String, backtrace: Backtrace },
    #[snafu(display("theme {theme} is already among the extended themes"))]
    ThemeExtendsDuplicate { theme: String, backtrace: Backtrace },
    #[snafu(display("theme {theme} cannot move further that way"))]
    ThemeExtendsMove { theme: String, backtrace: Backtrace },
    #[snafu(display("the pinned themes are not exactly the theme and its parents ({namespace})"))]
    ThemeClosure { namespace: String, backtrace: Backtrace },
    #[snafu(display("shipped widgets do not compile: {names}"))]
    TrustedPackBroken { names: String, backtrace: Backtrace },
    #[snafu(display("version {version} of theme {id} not found"))]
    ThemeVersionMissing { id: uuid::Uuid, version: oku_slides_core::PackVersion, backtrace: Backtrace },
    #[snafu(display("invalid manifest for theme {id}"))]
    ThemeJson { id: uuid::Uuid, source: serde_json::Error, backtrace: Backtrace },
    #[snafu(display("manifest of theme {found} given for theme {id}"))]
    ThemeIdMismatch { id: uuid::Uuid, found: uuid::Uuid, backtrace: Backtrace },
    #[snafu(display("invalid value for {path}: {reason}"))]
    InvalidTokenValue { path: String, reason: String, backtrace: Backtrace },
    #[snafu(display("{path} is used by: {}", users.join(", ")))]
    TokenInUse { path: String, users: Vec<String>, backtrace: Backtrace },
    #[snafu(display("unreadable help deck"))]
    HelpDeck { source: oku_slides_core::DeckJsonError, backtrace: Backtrace },
    #[snafu(display("unreadable version"))]
    Version { source: oku_slides_core::ReplicaError, backtrace: Backtrace },
    #[snafu(display("invalid widget name: {}", label(name)))]
    InvalidWidgetName { name: String, backtrace: Backtrace },
    #[snafu(display("widget {name} is larger than {max} KiB"))]
    WidgetTooLarge { name: String, max: usize, backtrace: Backtrace },
    #[snafu(display("widget {name} contains a nul character"))]
    WidgetHasNul { name: String, backtrace: Backtrace },
    #[snafu(display("widget {name} names colors not every theme defines: {}", colors.iter().map(|c| label(c)).collect::<Vec<_>>().join(", ")))]
    WidgetThemeColor { name: String, colors: Vec<String>, allowed: Vec<String>, backtrace: Backtrace },
    #[snafu(display("the guide is longer than {max} characters"))]
    GuideTooLong { max: usize, backtrace: Backtrace },
    #[snafu(display("the guide holds a null character"))]
    GuideHasNul { backtrace: Backtrace },
    #[snafu(display("cannot write the guide approvals {}", path.display()))]
    GuideApprovalsWrite { path: PathBuf, source: StorageError, backtrace: Backtrace },
    #[snafu(display("cannot save the knowledge approvals"))]
    KnowledgeApprovalsWrite { backtrace: Backtrace },
    #[snafu(display("knowledge file {}: {reason}", label(path)))]
    KnowledgeStamp { path: String, reason: oku_slides_core::FrontmatterReason, backtrace: Backtrace },
    #[snafu(display("no random bytes for the knowledge stamp"))]
    KnowledgeStampRandom { source: getrandom::Error, backtrace: Backtrace },
    #[snafu(display("the knowledge approvals file is damaged"))]
    KnowledgeApprovalsDamaged { backtrace: Backtrace },
    #[snafu(display("the document could not be extracted"))]
    KnowledgeImportFailed { source: oku_slides_render::RenderError, backtrace: Backtrace },
    #[snafu(display("the document was not imported: {refusal}"))]
    KnowledgeImportRefused { refusal: oku_slides_core::knowledge::ExtractRefusal, backtrace: Backtrace },
    #[snafu(display("attachment {} is no longer kept", label(id)))]
    AttachmentGone { id: String, backtrace: Backtrace },
    #[snafu(display("attachment {} is an image, not a document", label(id)))]
    NotADocument { id: String, backtrace: Backtrace },
    #[snafu(display("{} cannot receive an import", label(path)))]
    ImportPathInvalid { path: String, backtrace: Backtrace },
    #[snafu(display("{} is not an earlier import", label(path)))]
    ImportTargetNotImport { path: String, backtrace: Backtrace },
    #[snafu(display("{} was edited since its import", label(path)))]
    ImportTargetEdited { path: String, backtrace: Backtrace },
    #[snafu(display("another document import is running"))]
    KnowledgeImportBusy { backtrace: Backtrace },
    #[snafu(display("the data canvas selection is invalid"))]
    CanvasSelectionInvalid { backtrace: Backtrace },
    #[snafu(display("the tab changed during the import"))]
    ImportTabChanged { backtrace: Backtrace },
    #[snafu(display("a pack holds at most {max} widget files"))]
    TooManyWidgets { max: usize, backtrace: Backtrace },
    #[snafu(display("widget {name} is still used by: {}", uses.join(", ")))]
    WidgetInUse { name: String, uses: Vec<String>, backtrace: Backtrace },
    #[snafu(display("widget not found: {}", label(name)))]
    UnknownWidget { name: String, backtrace: Backtrace },
    #[snafu(display("widget file does not compile: {name}"))]
    WidgetInvalid { name: String, backtrace: Backtrace },
    #[snafu(display("{} is not a parameter of this widget", label(param)))]
    TrialUndeclared { param: String, backtrace: Backtrace },
    #[snafu(display("{} cannot be set in the preview", label(param)))]
    TrialFixed { param: String, backtrace: Backtrace },
    #[snafu(display("trial value too long for {param}"))]
    TrialTooLong { param: String, backtrace: Backtrace },
    #[snafu(display("trial value refused for {param}"))]
    TrialValue { param: String, source: oku_slides_core::OpError, backtrace: Backtrace },
    #[snafu(display("trial value of {param} cannot be stored"))]
    TrialEncode { param: String, source: serde_json::Error, backtrace: Backtrace },
    #[snafu(display("widget already exists: {name}"))]
    WidgetExists { name: String, backtrace: Backtrace },
    #[snafu(display("no free name for a copy of {from}"))]
    NoFreeCopyName { from: String, backtrace: Backtrace },
    #[snafu(display("the new order must list each item once"))]
    WidgetOrderMismatch { missing: Vec<String>, extra: Vec<String>, backtrace: Backtrace },
    #[snafu(display("the request is longer than {max} bytes"))]
    RequestTooLarge { max: usize, backtrace: Backtrace },
}

impl SessionError {
    /// The error's category, which the interface and the tests tell apart.
    #[must_use]
    #[expect(clippy::too_many_lines, reason = "lookup table: one kind per variant")]
    pub fn kind(&self) -> SessionErrorKind {
        use SessionInner::{
            AgentForm, AgentWindowForbidden, AttachmentGone, BaseStale, Bases, BuiltinNotAhead, BuiltinPack,
            CannotPresent, CanvasSelectionInvalid, Chart, ChartKindShared, DeckJson, DeckOnly, DeckPackMismatch,
            EditingPack, FieldNeeded, GuideApprovalsWrite, GuideHasNul, GuideTooLong, HelpDeck, HistoryNotOpen,
            HostKey, Import, ImportPathInvalid, ImportTabChanged, ImportTargetEdited, ImportTargetNotImport, InHistory,
            InPackTab, InvalidTokenValue, InvalidWidgetName, KnowledgeApprovalInvalid, KnowledgeApprovalsDamaged,
            KnowledgeApprovalsWrite, KnowledgeAssetUnavailable, KnowledgeAwaiting, KnowledgeChangeAwaiting,
            KnowledgeChanged, KnowledgeDirInvalid, KnowledgeIdNotFound, KnowledgeImportBusy, KnowledgeImportFailed,
            KnowledgeImportRefused, KnowledgeNotFound, KnowledgeOpsInPreview, KnowledgePathInvalid,
            KnowledgeQueryInvalid, KnowledgeStamp, KnowledgeStampRandom, KnowledgeTooLargeToApprove, LeaseMissing,
            MergeUnrelated, NamespaceChanged, NamespaceReserved, NamespaceTaken, NoChart, NoFreeCopyName, NoLibraryDir,
            NoPath, NoSlide, NoTable, NoWorkDir, NotADocument, NotEditingPack, NotHeld, NotHelp, NotOkuSlides,
            NotPinned, NotRendered, Op, PackAlreadyCurrent, PackIdMismatch, PackJson, PackKindChanged, PackManifest,
            PackModePreview, PackModeSlides, PackNotInstalled, PackNotMakeCurrent, PackOfferExpired, PackOpenInTab,
            PackPinMismatch, PackTabNotFresh, PackTokens, PackVersionMissing, Paste, Pdf, Prepare, QueryInputPending,
            QueryNoResult, QueryPasteNoResult, QueryReadNoResult, Read, ReadOnly, ReceivedParentMissing, Registry,
            Render, ReplicaFull, RequestTooLarge, RequiresCycle, Response, RowColorUnknownRow, SingleDocument, Sources,
            SourcesOverBudget, TargetExists, ThemeClosure, ThemeCycle, ThemeExtendsDuplicate, ThemeExtendsMove,
            ThemeIdMismatch, ThemeJson, ThemeNotOutdated, ThemeOpenInTab, ThemeVersionMissing, TokenInUse,
            TooManyWidgets, TrialEncode, TrialFixed, TrialTooLong, TrialUndeclared, TrialValue, TrustedPackBroken,
            Tune, TurnNotOnTop, UndoCompensationFailed, UndoInPackTab, UnknownAsset, UnknownField, UnknownNamespace,
            UnknownOwner, UnknownPack, UnknownTab, UnknownTheme, UnknownWidget, UnknownWindow, Unsaved, Version,
            ViewUnfollowed, WaterfallKindUnknown, WidgetExists, WidgetHasNul, WidgetInUse, WidgetInvalid,
            WidgetOrderMismatch, WidgetThemeColor, WidgetTooLarge, Write, WrongDocument,
        };
        match *self.0 {
            Read { .. } | Write { .. } | GuideApprovalsWrite { .. } | Bases { .. } => SessionErrorKind::File,
            KnowledgeApprovalsWrite { .. } => SessionErrorKind::KnowledgeApprovalsWrite,
            KnowledgeStamp { .. } => SessionErrorKind::KnowledgeStamp,
            KnowledgeStampRandom { .. } => SessionErrorKind::KnowledgeStampRandom,
            KnowledgeApprovalsDamaged { .. } => SessionErrorKind::KnowledgeApprovalsDamaged,
            KnowledgeImportFailed { .. } => SessionErrorKind::KnowledgeImportFailed,
            KnowledgeImportRefused { .. } => SessionErrorKind::KnowledgeImportRefused,
            AttachmentGone { .. } => SessionErrorKind::AttachmentGone,
            NotADocument { .. } => SessionErrorKind::NotADocument,
            ImportPathInvalid { .. } => SessionErrorKind::ImportPathInvalid,
            ImportTargetNotImport { .. } => SessionErrorKind::ImportTargetNotImport,
            ImportTargetEdited { .. } => SessionErrorKind::ImportTargetEdited,
            KnowledgeImportBusy { .. } => SessionErrorKind::KnowledgeImportBusy,
            CanvasSelectionInvalid { .. } => SessionErrorKind::CanvasSelectionInvalid,
            ImportTabChanged { .. } => SessionErrorKind::ImportTabChanged,
            NotOkuSlides { .. } => SessionErrorKind::NotOkuSlides,
            Pdf { .. }
            | Sources { .. }
            | DeckJson { .. }
            | PackJson { .. }
            | PackManifest { .. }
            | PackTokens { .. }
            | PackIdMismatch { .. }
            | PackPinMismatch { .. }
            | ThemeJson { .. }
            | ThemeIdMismatch { .. }
            | Version { .. }
            | HelpDeck { .. } => SessionErrorKind::InvalidDocument,
            Op { .. } | Prepare { .. } => SessionErrorKind::Op,
            Render { .. } | NotRendered { .. } | Registry { .. } | TrustedPackBroken { .. } => SessionErrorKind::Render,
            NoPath { .. } => SessionErrorKind::NoPath,
            NoSlide { .. } => SessionErrorKind::NoSlide,
            NoChart { .. } => SessionErrorKind::NoChart,
            NoTable { .. } => SessionErrorKind::NoTable,
            Chart { .. } => SessionErrorKind::Chart,
            ChartKindShared { .. } => SessionErrorKind::ChartKindShared,
            BuiltinNotAhead { .. } => SessionErrorKind::BuiltinNotAhead,
            BuiltinPack { .. } => SessionErrorKind::BuiltinPack,
            NoLibraryDir { .. } => SessionErrorKind::NoLibraryDir,
            UnknownPack { .. } => SessionErrorKind::UnknownPack,
            PackVersionMissing { .. } => SessionErrorKind::PackVersionMissing,
            PackNotInstalled { .. } => SessionErrorKind::PackNotInstalled,
            NotHeld { .. } => SessionErrorKind::NotHeld,
            ReceivedParentMissing { .. } => SessionErrorKind::ReceivedParentMissing,
            DeckOnly { .. } => SessionErrorKind::DeckOnly,
            PackNotMakeCurrent { .. } => SessionErrorKind::PackNotMakeCurrent,
            PackAlreadyCurrent { .. } => SessionErrorKind::PackAlreadyCurrent,
            ThemeNotOutdated { .. } => SessionErrorKind::ThemeNotOutdated,
            NamespaceTaken { .. } => SessionErrorKind::NamespaceTaken,
            NamespaceReserved { .. } => SessionErrorKind::NamespaceReserved,
            NamespaceChanged { .. } => SessionErrorKind::NamespaceChanged,
            PackKindChanged { .. } => SessionErrorKind::PackKindChanged,
            UnknownNamespace { .. } | NotPinned { .. } => SessionErrorKind::UnknownNamespace,
            RequiresCycle { .. } => SessionErrorKind::RequiresCycle,
            Import { .. } => SessionErrorKind::Import,
            Tune { .. } => SessionErrorKind::ImportTune,
            EditingPack { .. } => SessionErrorKind::EditingPack,
            InPackTab { .. } => SessionErrorKind::InPackTab,
            PackOpenInTab { .. } => SessionErrorKind::PackOpenInTab,
            UndoInPackTab { .. } => SessionErrorKind::UndoInPackTab,
            DeckPackMismatch { .. } => SessionErrorKind::DeckPackMismatch,
            UndoCompensationFailed { .. } => SessionErrorKind::UndoCompensationFailed,
            ThemeOpenInTab { .. } => SessionErrorKind::ThemeOpenInTab,
            PackOfferExpired { .. } => SessionErrorKind::PackOfferExpired,
            PackTabNotFresh { .. } => SessionErrorKind::PackTabNotFresh,
            LeaseMissing { .. } => SessionErrorKind::LeaseMissing,
            NotEditingPack { .. } => SessionErrorKind::NotEditingPack,
            PackModeSlides { .. } => SessionErrorKind::PackModeSlides,
            PackModePreview { .. } => SessionErrorKind::PackModePreview,
            WrongDocument { .. } => SessionErrorKind::WrongDocument,
            KnowledgeOpsInPreview { .. } => SessionErrorKind::KnowledgeOpsInPreview,
            KnowledgeChangeAwaiting { .. } => SessionErrorKind::KnowledgeChangeAwaiting,
            KnowledgeNotFound { .. } => SessionErrorKind::KnowledgeNotFound,
            KnowledgeAwaiting { .. } => SessionErrorKind::KnowledgeAwaiting,
            KnowledgePathInvalid { .. } => SessionErrorKind::KnowledgePathInvalid,
            KnowledgeDirInvalid { .. } => SessionErrorKind::KnowledgeDirInvalid,
            KnowledgeQueryInvalid { .. } => SessionErrorKind::KnowledgeQueryInvalid,
            KnowledgeIdNotFound { .. } => SessionErrorKind::KnowledgeIdNotFound,
            KnowledgeChanged { .. } => SessionErrorKind::KnowledgeChanged,
            KnowledgeTooLargeToApprove { .. } => SessionErrorKind::KnowledgeTooLargeToApprove,
            KnowledgeApprovalInvalid { .. } => SessionErrorKind::KnowledgeApprovalInvalid,
            KnowledgeAssetUnavailable { .. } => SessionErrorKind::KnowledgeAssetUnavailable,
            HostKey { .. } => SessionErrorKind::HostKey,
            Response { .. } => SessionErrorKind::Response,
            AgentForm { .. } => SessionErrorKind::AgentForm,
            Paste { .. } => SessionErrorKind::Paste,
            UnknownAsset { .. } => SessionErrorKind::UnknownAsset,
            SourcesOverBudget { .. } => SessionErrorKind::SourcesOverBudget,
            ReplicaFull { .. } => SessionErrorKind::ReplicaFull,
            BaseStale { .. } => SessionErrorKind::BaseStale,
            ViewUnfollowed { .. } => SessionErrorKind::ViewUnfollowed,
            RowColorUnknownRow { .. } => SessionErrorKind::RowColorUnknownRow,
            WaterfallKindUnknown { .. } => SessionErrorKind::WaterfallKindUnknown,
            QueryNoResult { .. } => SessionErrorKind::QueryNoResult,
            QueryPasteNoResult { .. } => SessionErrorKind::QueryPasteNoResult,
            QueryReadNoResult { .. } => SessionErrorKind::QueryReadNoResult,
            QueryInputPending { .. } => SessionErrorKind::QueryInputPending,
            UnknownOwner { .. } => SessionErrorKind::UnknownOwner,
            UnknownField { .. } => SessionErrorKind::UnknownField,
            FieldNeeded { .. } => SessionErrorKind::FieldNeeded,
            UnknownTab { .. } => SessionErrorKind::UnknownTab,
            UnknownWindow { .. } => SessionErrorKind::UnknownWindow,
            AgentWindowForbidden { .. } => SessionErrorKind::AgentWindowForbidden,
            SingleDocument { .. } => SessionErrorKind::SingleDocument,
            Unsaved { .. } => SessionErrorKind::Unsaved,
            MergeUnrelated { .. } => SessionErrorKind::MergeUnrelated,
            HistoryNotOpen { .. } => SessionErrorKind::HistoryNotOpen,
            InHistory { .. } => SessionErrorKind::InHistory,
            TargetExists { .. } => SessionErrorKind::TargetExists,
            ReadOnly { .. } => SessionErrorKind::ReadOnly,
            CannotPresent { .. } => SessionErrorKind::CannotPresent,
            NotHelp { .. } => SessionErrorKind::NotHelp,
            NoWorkDir { .. } => SessionErrorKind::NoWorkDir,
            TurnNotOnTop { .. } => SessionErrorKind::TurnNotOnTop,
            UnknownTheme { .. } => SessionErrorKind::UnknownTheme,
            ThemeCycle { .. } => SessionErrorKind::ThemeCycle,
            ThemeExtendsDuplicate { .. } => SessionErrorKind::ThemeExtendsDuplicate,
            ThemeExtendsMove { .. } => SessionErrorKind::ThemeExtendsMove,
            ThemeClosure { .. } => SessionErrorKind::ThemeClosure,
            ThemeVersionMissing { .. } => SessionErrorKind::ThemeVersionMissing,
            InvalidTokenValue { .. } => SessionErrorKind::InvalidTokenValue,
            TokenInUse { .. } => SessionErrorKind::TokenInUse,
            InvalidWidgetName { .. }
            | WidgetTooLarge { .. }
            | WidgetHasNul { .. }
            | WidgetThemeColor { .. }
            | TooManyWidgets { .. }
            | WidgetExists { .. }
            | NoFreeCopyName { .. }
            | WidgetOrderMismatch { .. } => SessionErrorKind::InvalidWidget,
            GuideTooLong { .. } | GuideHasNul { .. } => SessionErrorKind::InvalidGuide,
            WidgetInUse { .. } => SessionErrorKind::WidgetInUse,
            UnknownWidget { .. } => SessionErrorKind::UnknownWidget,
            WidgetInvalid { .. } => SessionErrorKind::WidgetInvalid,
            TrialUndeclared { .. } => SessionErrorKind::TrialUndeclared,
            TrialFixed { .. } => SessionErrorKind::TrialFixed,
            TrialTooLong { .. } => SessionErrorKind::TrialTooLong,
            TrialValue { .. } => SessionErrorKind::TrialValue,
            TrialEncode { .. } => SessionErrorKind::TrialEncode,
            RequestTooLarge { .. } => SessionErrorKind::RequestTooLarge,
        }
    }

    /// La nature du refus d'un outil d'ajustement de l'import, pour une erreur [`SessionErrorKind::ImportTune`].
    #[must_use]
    pub fn tune_kind(&self) -> Option<crate::import::TuneErrorKind> {
        match &*self.0 {
            SessionInner::Tune { source, .. } => Some(source.kind()),
            _ => None,
        }
    }

    /// The kind of a failed import, for a [`SessionErrorKind::Import`] error.
    #[must_use]
    pub fn import_kind(&self) -> Option<crate::import::ImportErrorKind> {
        match &*self.0 {
            SessionInner::Import { source, .. } => Some(source.kind()),
            _ => None,
        }
    }

    /// L'erreur de transaction, si une opération a été refusée.
    #[must_use]
    pub fn transaction(&self) -> Option<&oku_slides_core::TransactionError> {
        match &*self.0 {
            SessionInner::Op { source, .. } => Some(source),
            _ => None,
        }
    }

    /// Why the tab cannot present, for a [`SessionErrorKind::CannotPresent`] error.
    #[must_use]
    pub fn present_refusal(&self) -> Option<crate::PresentRefusal> {
        match *self.0 {
            SessionInner::CannotPresent { reason, .. } => Some(reason),
            _ => None,
        }
    }

    /// The Fluent key of a refused attachment, for a [`SessionErrorKind::Paste`] error.
    #[must_use]
    pub fn paste_reason_key(&self) -> Option<&'static str> {
        match &*self.0 {
            SessionInner::Paste { reason, .. } => Some(reason.key()),
            _ => None,
        }
    }

    /// Pourquoi une surface de l'agent est refusée, pour une erreur [`SessionErrorKind::AgentForm`].
    #[must_use]
    pub fn agent_form_reason(&self) -> Option<&crate::agent::AgentFormReason> {
        match &*self.0 {
            SessionInner::AgentForm { reason, .. } => Some(reason),
            _ => None,
        }
    }

    /// The label of the tab holding the lease, for a `PackOpenInTab` or `ThemeOpenInTab` error.
    #[must_use]
    pub(crate) fn lease_holder(&self) -> Option<&str> {
        match &*self.0 {
            SessionInner::PackOpenInTab { tab, .. } | SessionInner::ThemeOpenInTab { tab, .. } => Some(tab),
            _ => None,
        }
    }

    /// L'erreur de rendu d'en dessous, s'il y en a une (sonde des widgets comprise).
    pub(crate) fn render_error(&self) -> Option<&oku_slides_render::RenderError> {
        match &*self.0 {
            SessionInner::Render { source, .. } => Some(source),
            SessionInner::Registry { source, .. } => source.render_error(),
            _ => None,
        }
    }

    /// L'erreur des widgets à l'origine de celle-ci, s'il y en a une.
    #[cfg(test)]
    pub(crate) fn registry_error(&self) -> Option<&oku_slides_render::RegistryError> {
        match &*self.0 {
            SessionInner::Registry { source, .. } => Some(source),
            _ => None,
        }
    }

    /// L'erreur et ses causes, sur une ligne.
    #[must_use]
    pub fn one_line(&self) -> String {
        oku_slides_platform::errors::one_line(self)
    }
}

/// L'erreur d'une fusion : une autre présentation (sans origine commune)
/// a sa propre variante, les autres erreurs de sources restent `Sources`.
pub(crate) fn merge_error(source: oku_slides_core::SourcesError) -> SessionError {
    use oku_slides_core::{ReplicaErrorKind, SourcesErrorKind};
    if source.kind() == SourcesErrorKind::Replica(ReplicaErrorKind::Unrelated) {
        MergeUnrelatedSnafu.into_error(source).into()
    } else {
        SourcesSnafu.into_error(source).into()
    }
}

/// Result of session operations, with [`SessionError`] as the default error.
pub type Result<T, E = SessionError> = std::result::Result<T, E>;

/// Le refus d'une chaîne de thèmes, comme le cœur le dit pour l'op `set_theme`.
///
/// Une boucle donne `ThemeCycle`, un thème manquant ou de trop `ThemeClosure`.
pub(crate) fn theme_chain_error(e: oku_slides_core::ThemeChainError) -> SessionError {
    use oku_slides_core::ThemeChainError as E;
    match e {
        E::Cycle { chain } => {
            let chain = chain.iter().map(oku_slides_core::Namespace::as_str).collect::<Vec<_>>().join(" → ");
            ThemeCycleSnafu { chain }.build().into()
        }
        E::Missing { namespace } | E::Extra { namespace } => {
            ThemeClosureSnafu { namespace: namespace.as_str() }.build().into()
        }
        // Une variante ajoutée au cœur : dite comme une fermeture refusée.
        _ => ThemeClosureSnafu { namespace: String::new() }.build().into(),
    }
}

impl Localize for SessionError {
    /// Le message, ou celui de l'erreur d'en dessous quand elle dit quelque
    /// chose à l'utilisateur (opération refusée, rendu, PDF).
    #[expect(clippy::too_many_lines, reason = "lookup table: one Fluent key per variant")]
    fn localize(&self, l: &Localizer) -> String {
        use SessionInner::{
            AgentForm, AgentWindowForbidden, AttachmentGone, BaseStale, Bases, BuiltinNotAhead, BuiltinPack,
            CannotPresent, CanvasSelectionInvalid, Chart, ChartKindShared, DeckJson, DeckOnly, DeckPackMismatch,
            EditingPack, FieldNeeded, GuideApprovalsWrite, GuideHasNul, GuideTooLong, HelpDeck, HistoryNotOpen,
            HostKey, Import, ImportPathInvalid, ImportTabChanged, ImportTargetEdited, ImportTargetNotImport, InHistory,
            InPackTab, InvalidTokenValue, InvalidWidgetName, KnowledgeApprovalInvalid, KnowledgeApprovalsDamaged,
            KnowledgeApprovalsWrite, KnowledgeAssetUnavailable, KnowledgeAwaiting, KnowledgeChangeAwaiting,
            KnowledgeChanged, KnowledgeDirInvalid, KnowledgeIdNotFound, KnowledgeImportBusy, KnowledgeImportFailed,
            KnowledgeImportRefused, KnowledgeNotFound, KnowledgeOpsInPreview, KnowledgePathInvalid,
            KnowledgeQueryInvalid, KnowledgeStamp, KnowledgeStampRandom, KnowledgeTooLargeToApprove, LeaseMissing,
            MergeUnrelated, NamespaceChanged, NamespaceReserved, NamespaceTaken, NoChart, NoFreeCopyName, NoLibraryDir,
            NoPath, NoSlide, NoTable, NoWorkDir, NotADocument, NotEditingPack, NotHeld, NotHelp, NotOkuSlides,
            NotPinned, NotRendered, Op, PackAlreadyCurrent, PackIdMismatch, PackJson, PackKindChanged, PackManifest,
            PackModePreview, PackModeSlides, PackNotInstalled, PackNotMakeCurrent, PackOfferExpired, PackOpenInTab,
            PackPinMismatch, PackTabNotFresh, PackTokens, PackVersionMissing, Paste, Pdf, Prepare, QueryInputPending,
            QueryNoResult, QueryPasteNoResult, QueryReadNoResult, Read, ReadOnly, ReceivedParentMissing, Registry,
            Render, ReplicaFull, RequestTooLarge, RequiresCycle, Response, RowColorUnknownRow, SingleDocument, Sources,
            SourcesOverBudget, TargetExists, ThemeClosure, ThemeCycle, ThemeExtendsDuplicate, ThemeExtendsMove,
            ThemeIdMismatch, ThemeJson, ThemeNotOutdated, ThemeOpenInTab, ThemeVersionMissing, TokenInUse,
            TooManyWidgets, TrialEncode, TrialFixed, TrialTooLong, TrialUndeclared, TrialValue, TrustedPackBroken,
            Tune, TurnNotOnTop, UndoCompensationFailed, UndoInPackTab, UnknownAsset, UnknownField, UnknownNamespace,
            UnknownOwner, UnknownPack, UnknownTab, UnknownTheme, UnknownWidget, UnknownWindow, Unsaved, Version,
            ViewUnfollowed, WaterfallKindUnknown, WidgetExists, WidgetHasNul, WidgetInUse, WidgetInvalid,
            WidgetOrderMismatch, WidgetThemeColor, WidgetTooLarge, Write, WrongDocument,
        };
        let path_arg = |path: &PathBuf| [("path", path.display().to_string().into())];
        match &*self.0 {
            Read { path, .. } => l.tr_with("session-read", &path_arg(path)),
            Write { path, .. } => l.tr_with("session-write", &path_arg(path)),
            Bases { .. } => l.tr("session-bases-unavailable"),
            GuideApprovalsWrite { path, .. } => l.tr_with("session-guide-approvals-write", &path_arg(path)),
            KnowledgeApprovalsWrite { .. } => l.tr("session-knowledge-approvals-write"),
            KnowledgeStamp { path, reason, .. } => {
                l.tr_with("op-knowledge", &[("path", label(path).into()), ("reason", reason.message(l).into())])
            }
            KnowledgeStampRandom { .. } => l.tr("session-knowledge-stamp-random"),
            KnowledgeApprovalsDamaged { .. } => l.tr("session-knowledge-approvals-damaged"),
            KnowledgeImportFailed { .. } => l.tr("session-knowledge-import-failed"),
            KnowledgeImportRefused { refusal, .. } => {
                l.tr_with("session-knowledge-import-refused", &[("reason", l.tr(refusal.key()).into())])
            }
            AttachmentGone { .. } => l.tr("session-attachment-gone"),
            NotADocument { .. } => l.tr("session-not-a-document"),
            ImportPathInvalid { path, .. } => l.tr_with("session-import-path-invalid", &[("path", label(path).into())]),
            ImportTargetNotImport { path, .. } => {
                l.tr_with("session-import-target-not-import", &[("path", label(path).into())])
            }
            ImportTargetEdited { path, .. } => {
                l.tr_with("session-import-target-edited", &[("path", label(path).into())])
            }
            KnowledgeImportBusy { .. } => l.tr("session-knowledge-import-busy"),
            CanvasSelectionInvalid { .. } => l.tr("session-canvas-selection-invalid"),
            ImportTabChanged { .. } => l.tr("session-import-tab-changed"),
            NotOkuSlides { .. } => l.tr("session-not-oku-slides"),
            Pdf { source, .. } => source.localize(l),
            Sources { source, .. } => source.localize(l),
            DeckJson { .. } => l.tr("session-invalid-deck"),
            Op { source, .. } => source.localize(l),
            Prepare { source, .. } => source.localize(l),
            Render { source, .. } => source.localize(l),
            Registry { source, .. } => source.localize(l),
            NotRendered { .. } => l.tr("session-not-rendered"),
            NoPath { .. } => l.tr("session-no-path"),
            NoSlide { id, .. } => l.tr_with("session-no-slide", &[("id", label(id).into())]),
            NoChart { id, .. } => l.tr_with("session-no-chart", &[("subject", label(id).into())]),
            ChartKindShared { id, .. } => l.tr_with("session-chart-kind-shared", &[("subject", label(id).into())]),
            NoTable { id, .. } => l.tr_with("session-no-table", &[("subject", label(id).into())]),
            Chart { source, .. } => source.localize(l),
            BuiltinNotAhead { pack, .. } => l.tr_with("session-builtin-not-ahead", &[("pack", pack.as_str().into())]),
            BuiltinPack { .. } => l.tr("session-builtin-pack"),
            NoLibraryDir { .. } => l.tr("session-no-library-dir"),
            UnknownPack { id, .. } => l.tr_with("session-unknown-pack", &[("id", id.to_string().into())]),
            PackNotInstalled { pack, .. } => l.tr_with("session-pack-not-installed", &[("pack", pack.as_str().into())]),
            NotHeld { pack, .. } => l.tr_with("session-version-not-held", &[("pack", label(pack).into())]),
            ReceivedParentMissing { theme, parent, .. } => l.tr_with(
                "session-received-parent-missing",
                &[("theme", label(theme).into()), ("parent", label(parent).into())],
            ),
            PackVersionMissing { id, version, .. } => l.tr_with(
                "session-pack-version-missing",
                &[("id", id.to_string().into()), ("version", version.as_str().into())],
            ),
            PackJson { id, .. } | PackManifest { id, .. } | PackTokens { id, .. } => {
                l.tr_with("session-invalid-pack", &[("id", id.to_string().into())])
            }
            PackIdMismatch { id, found, .. } => l.tr_with(
                "session-pack-id-mismatch",
                &[("id", id.to_string().into()), ("found", found.to_string().into())],
            ),
            DeckOnly { id, .. } => l.tr_with("session-deck-only", &[("id", id.to_string().into())]),
            PackNotMakeCurrent { pack, .. } => {
                l.tr_with("session-pack-not-make-current", &[("pack", pack.as_str().into())])
            }
            PackAlreadyCurrent { pack, .. } => {
                l.tr_with("session-pack-already-current", &[("pack", pack.as_str().into())])
            }
            ThemeNotOutdated { theme, .. } => {
                l.tr_with("session-theme-not-outdated", &[("theme", theme.as_str().into())])
            }
            NamespaceReserved { namespace, .. } => {
                l.tr_with("session-namespace-reserved", &[("namespace", namespace.as_str().into())])
            }
            PackKindChanged { id, .. } => l.tr_with("session-pack-kind-changed", &[("id", id.to_string().into())]),
            NamespaceChanged { id, expected, found, .. } => l.tr_with(
                "session-namespace-changed",
                &[
                    ("id", id.to_string().into()),
                    ("expected", expected.as_str().into()),
                    ("found", found.as_str().into()),
                ],
            ),
            NamespaceTaken { namespace, owner, .. } => l.tr_with(
                "session-namespace-taken",
                &[("namespace", namespace.as_str().into()), ("owner", owner.as_str().into())],
            ),
            UnknownNamespace { namespace, .. } => {
                l.tr_with("session-unknown-namespace", &[("namespace", namespace.as_str().into())])
            }
            NotPinned { namespace, .. } => l.tr_with("op-unknown-namespace", &[("pack", namespace.as_str().into())]),
            RequiresCycle { chain, .. } => l.tr_with("session-requires-cycle", &[("chain", chain.as_str().into())]),
            PackPinMismatch { namespace, .. } => {
                l.tr_with("issue-pack-pin-mismatch", &[("pack", namespace.as_str().into())])
            }
            Import { source, .. } => source.localize(l),
            Tune { source, .. } => source.localize(l),
            EditingPack { .. } => l.tr("session-editing-pack"),
            InPackTab { .. } => l.tr("session-in-pack-tab"),
            PackOpenInTab { pack, tab, .. } => {
                l.tr_with("session-pack-open-in-tab", &[("pack", pack.as_str().into()), ("tab", tab.as_str().into())])
            }
            UndoInPackTab { pack, tab, .. } => {
                l.tr_with("session-undo-in-pack-tab", &[("pack", pack.as_str().into()), ("tab", tab.as_str().into())])
            }
            DeckPackMismatch { pack, .. } => l.tr_with("session-deck-pack-mismatch", &[("pack", pack.as_str().into())]),
            UndoCompensationFailed { .. } => l.tr("session-undo-compensation-failed"),
            ThemeOpenInTab { theme, tab, .. } => l.tr_with(
                "session-theme-open-in-tab",
                &[("theme", theme.as_str().into()), ("tab", tab.as_str().into())],
            ),
            PackOfferExpired { .. } => l.tr("session-pack-offer-expired"),
            PackTabNotFresh { .. } => l.tr("session-pack-tab-not-fresh"),
            LeaseMissing { .. } => l.tr("session-lease-missing"),
            NotEditingPack { .. } => l.tr("session-not-editing-pack"),
            PackModeSlides { .. } => l.tr("session-pack-mode-slides"),
            PackModePreview { .. } => l.tr("session-pack-mode-preview"),
            WrongDocument { kind, .. } => l.tr_with("session-wrong-document", &[("kind", kind.as_str().into())]),
            KnowledgeOpsInPreview { .. } => l.tr("session-knowledge-ops-in-preview"),
            KnowledgeChangeAwaiting { path, .. } => {
                l.tr_with("session-knowledge-change-awaiting", &[("path", label(path).into())])
            }
            KnowledgeNotFound { path, .. } => l.tr_with("session-knowledge-not-found", &[("path", label(path).into())]),
            KnowledgeAwaiting { path, .. } => l.tr_with("session-knowledge-awaiting", &[("path", label(path).into())]),
            KnowledgePathInvalid { path, reason, .. } => l.tr_with(
                "session-knowledge-path-invalid",
                &[("path", label(path).into()), ("reason", l.tr(reason.key()).into())],
            ),
            KnowledgeDirInvalid { dir, .. } => {
                l.tr_with("session-knowledge-dir-invalid", &[("dir", label(dir).into())])
            }
            KnowledgeQueryInvalid { max, .. } => {
                l.tr_with("session-knowledge-query-invalid", &[("max", (*max).into())])
            }
            KnowledgeIdNotFound { id, .. } => l.tr_with("session-knowledge-id-not-found", &[("id", label(id).into())]),
            KnowledgeChanged { path, .. } => l.tr_with("session-knowledge-changed", &[("path", label(path).into())]),
            KnowledgeTooLargeToApprove { path, .. } => {
                l.tr_with("session-knowledge-too-large-to-approve", &[("path", label(path).into())])
            }
            KnowledgeApprovalInvalid { .. } => l.tr("session-knowledge-approval-invalid"),
            KnowledgeAssetUnavailable { asset, .. } => {
                l.tr_with("session-knowledge-asset-unavailable", &[("asset", label(asset).into())])
            }
            HostKey { key, .. } => l.tr_with("session-host-key", &[("key", label(key).into())]),
            Response { .. } => l.tr("session-response"),
            Paste { reason, .. } => l.tr(reason.key()),
            UnknownAsset { .. } => l.tr("session-asset-unknown"),
            SourcesOverBudget { limit_mib, .. } => {
                l.tr_with("session-sources-over-budget", &[("limit", (*limit_mib).into())])
            }
            ReplicaFull { max_mib, .. } => l.tr_with("op-replica-full", &[("max", (*max_mib).into())]),
            BaseStale { data, .. } => l.tr_with("session-data-base-stale", &[("data", data.as_str().into())]),
            ViewUnfollowed { view, .. } => l.tr_with("session-data-view-unfollowed", &[("view", label(view).into())]),
            RowColorUnknownRow { .. } => l.tr("session-row-color-unknown-row"),
            WaterfallKindUnknown { .. } => l.tr("session-waterfall-kind-unknown"),
            QueryNoResult { data, .. } => l.tr_with("session-data-query-no-result", &[("data", data.as_str().into())]),
            QueryPasteNoResult { data, .. } => {
                l.tr_with("session-data-query-paste-no-result", &[("data", data.as_str().into())])
            }
            QueryReadNoResult { data, .. } => {
                l.tr_with("session-data-query-read-no-result", &[("data", data.as_str().into())])
            }
            QueryInputPending { name, .. } => {
                l.tr_with("session-data-query-input-pending", &[("name", name.as_str().into())])
            }
            AgentForm { reason, .. } => l.tr_with("session-agent-form", &[("reason", reason.localize(l).into())]),
            UnknownOwner { slide, owner, .. } => {
                l.tr_with("session-unknown-owner", &[("slide", label(slide).into()), ("owner", label(owner).into())])
            }
            UnknownField { owner, field, .. } => {
                l.tr_with("session-unknown-field", &[("owner", label(owner).into()), ("field", label(field).into())])
            }
            FieldNeeded { owner, .. } => l.tr_with("session-field-needed", &[("owner", label(owner).into())]),
            UnknownTab { .. } => l.tr("session-unknown-tab"),
            UnknownWindow { .. } => l.tr("session-unknown-window"),
            AgentWindowForbidden { .. } => l.tr("session-agent-window-forbidden"),
            SingleDocument { .. } => l.tr("session-single-document"),
            Unsaved { title, .. } => l.tr_with("session-unsaved", &[("title", title.as_str().into())]),
            MergeUnrelated { .. } => l.tr("replica-unrelated"),
            HistoryNotOpen { .. } => l.tr("session-history-not-open"),
            InHistory { .. } => l.tr("session-in-history"),
            TargetExists { .. } => l.tr("session-target-exists"),
            ReadOnly { .. } => l.tr("session-read-only"),
            CannotPresent { reason, .. } => l.tr(reason.key()),
            NotHelp { .. } => l.tr("session-not-help"),
            NoWorkDir { .. } => l.tr("session-no-work-dir"),
            TurnNotOnTop { .. } => l.tr("session-turn-not-on-top"),
            UnknownTheme { theme, .. } => l.tr_with("session-unknown-theme", &[("theme", label(theme).into())]),
            ThemeCycle { chain, .. } => l.tr_with("session-theme-cycle", &[("chain", chain.as_str().into())]),
            ThemeExtendsDuplicate { theme, .. } => {
                l.tr_with("session-theme-extends-duplicate", &[("theme", theme.as_str().into())])
            }
            ThemeExtendsMove { theme, .. } => {
                l.tr_with("session-theme-extends-move", &[("theme", theme.as_str().into())])
            }
            ThemeClosure { namespace, .. } => {
                l.tr_with("session-theme-closure", &[("namespace", namespace.as_str().into())])
            }
            TrustedPackBroken { names, .. } => l.tr_with("session-widgets-broken", &[("names", names.as_str().into())]),
            ThemeVersionMissing { id, version, .. } => l.tr_with(
                "session-theme-version-missing",
                &[("id", id.to_string().into()), ("version", version.as_str().into())],
            ),
            ThemeJson { id, .. } => l.tr_with("session-invalid-theme", &[("id", id.to_string().into())]),
            ThemeIdMismatch { id, found, .. } => l.tr_with(
                "session-theme-id-mismatch",
                &[("id", id.to_string().into()), ("found", found.to_string().into())],
            ),
            InvalidTokenValue { path, reason, .. } => l.tr_with(
                "session-invalid-token-value",
                &[("path", path.as_str().into()), ("reason", l.tr(&format!("session-token-reason-{reason}")).into())],
            ),
            TokenInUse { path, users, .. } => {
                l.tr_with("session-token-in-use", &[("path", path.as_str().into()), ("users", users.join(", ").into())])
            }
            HelpDeck { .. } => l.tr("session-help-deck"),
            Version { source, .. } => source.localize(l),
            InvalidWidgetName { name, .. } => l.tr_with("session-invalid-widget-name", &[("name", label(name).into())]),
            WidgetTooLarge { name, max, .. } => {
                l.tr_with("session-widget-too-large", &[("name", name.as_str().into()), ("max", (*max).into())])
            }
            WidgetHasNul { name, .. } => l.tr_with("session-widget-nul", &[("name", name.as_str().into())]),
            WidgetThemeColor { name, colors, allowed, .. } => l.tr_with(
                "session-widget-theme-color",
                &[
                    ("name", name.as_str().into()),
                    ("colors", colors.iter().map(|c| label(c)).collect::<Vec<_>>().join(", ").into()),
                    ("allowed", allowed.join(", ").into()),
                ],
            ),
            GuideTooLong { max, .. } => l.tr_with("session-guide-too-long", &[("max", (*max).into())]),
            GuideHasNul { .. } => l.tr("session-guide-has-nul"),
            TooManyWidgets { max, .. } => l.tr_with("session-too-many-widgets", &[("max", (*max).into())]),
            WidgetInUse { name, uses, .. } => {
                l.tr_with("session-widget-in-use", &[("name", name.as_str().into()), ("uses", uses.join(", ").into())])
            }
            UnknownWidget { name, .. } => l.tr_with("session-unknown-widget", &[("name", label(name).into())]),
            WidgetInvalid { name, .. } => l.tr_with("session-widget-invalid", &[("name", name.as_str().into())]),
            TrialUndeclared { param, .. } => l.tr_with("session-trial-undeclared", &[("param", label(param).into())]),
            TrialFixed { param, .. } => l.tr_with("session-trial-fixed", &[("param", label(param).into())]),
            TrialTooLong { param, .. } => l.tr_with("session-trial-too-long", &[("param", param.as_str().into())]),
            TrialValue { param, source, .. } => l.tr_with(
                "session-trial-value",
                &[("param", param.as_str().into()), ("reason", source.localize(l).into())],
            ),
            TrialEncode { param, .. } => l.tr_with("session-trial-encode", &[("param", param.as_str().into())]),
            WidgetExists { name, .. } => l.tr_with("session-widget-exists", &[("name", name.as_str().into())]),
            NoFreeCopyName { from, .. } => l.tr_with("session-widget-no-copy-name", &[("from", from.as_str().into())]),
            WidgetOrderMismatch { missing, extra, .. } => {
                let names = |list: &[String]| if list.is_empty() { "—".to_owned() } else { list.join(", ") };
                l.tr_with(
                    "session-widget-order-mismatch",
                    &[("missing", names(missing).into()), ("extra", names(extra).into())],
                )
            }
            RequestTooLarge { max, .. } => l.tr_with("session-request-too-large", &[("mib", (*max / MIB).into())]),
        }
    }
}
