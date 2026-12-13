//! Les requêtes de l'interface (même forme pour Tauri et HTTP), et leur
//! traitement par la session (`Session::handle`).

use std::path::PathBuf;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use snafu::ResultExt;
use uuid::Uuid;

use oku_slides_core::{GuideKind, Namespace, Op, PackKind};

use crate::error::{EditingPackSnafu, InHistorySnafu, ReadOnlySnafu, ResponseSnafu};
use crate::guide_approvals::VersionRef;
use crate::knowledge_review::KnowledgeApproval;
use crate::theme_extends::ExtendsEdit;
use crate::views::UiState;
use crate::{Mode, PreviewFormat, PreviewSpan, Result, Session};

/// Widget to show data under: chart or table.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum View {
    /// A chart.
    Chart,
    /// A table.
    Table,
}

/// Ordre d'une sauvegarde de l'état d'interface : chacune part tout de suite, sans attendre la
/// précédente, et peut donc arriver après une plus récente. `page` est tiré au chargement de la page,
/// `seq` croît pour chaque sauvegarde de cette page. Ni montré, ni gardé pour la reprise.
///
/// Limite : une autre `page` est toujours acceptée (rechargement), donc une requête tardive de
/// l'ancienne page, arrivée après une de la nouvelle, passe ; la sauvegarde suivante la corrige.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct UiOrder {
    /// Drawn when the page loads: tells a reload apart.
    pub page: String,
    /// Grows with each save from this page.
    pub seq: u64,
}

#[path = "request_class.rs"]
mod request_class;

/// Une requête de l'interface (même forme pour Tauri et HTTP).
#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "cmd", rename_all = "snake_case")]
pub enum Request {
    /// The state of the open deck (`Snapshot`), without changing anything.
    Snapshot,
    /// Enregistre ; sans `overwrite`, un fichier changé sur disque est
    /// d'abord fusionné (même deck) ou laissé tel quel (autre deck, signalé
    /// par `disk_replaced` dans le snapshot).
    Save {
        /// New file of the deck; when absent, its current file.
        path: Option<PathBuf>,
        /// Overwrites the file without merging what changed on disk.
        #[serde(default)]
        overwrite: bool,
    },
    /// The view of slide `id` for the stage (`SlideView`).
    Slide {
        /// Id of the slide.
        id: String,
    },
    /// Les slides où `query` apparaît (tableau de `SearchHit`), titres d'abord.
    Search {
        /// Text searched for in the slides.
        query: String,
    },
    /// The SVG of the page of slide `id`.
    Svg {
        /// Id of the slide.
        id: String,
    },
    /// Applies ops to the deck in one undo step named `label`.
    Apply {
        /// Label of the undo step, in the user's language.
        label: String,
        /// Ops applied together, in order.
        ops: Vec<Op>,
        /// Clé de session de saisie : les `Apply` consécutifs de même clé
        /// forment une étape d'annulation.
        #[serde(default)]
        merge: Option<String>,
    },
    /// Places images dropped or pasted on a slide: `ops` applied as one undo step named `label`,
    /// with the `images` (base64) they cite, checked as pasted images (`Session::add_images`).
    AddImages {
        /// Label of the undo step, in the user's language.
        label: String,
        /// The images' bytes, in base64.
        images: Vec<String>,
        /// Ops applied together, in order; they cite the images by asset id.
        ops: Vec<Op>,
    },
    /// In a pack tab, previews the working deck in theme `theme`, silently.
    ///
    /// `theme`: its namespace, id or name, case-insensitive, as for [`crate::embed_theme`]. No undo step,
    /// not unsaved work; refused outside a pack tab.
    SetPreviewTheme {
        /// Targeted theme: namespace, id or name.
        theme: String,
    },
    /// Undoes the deck's last step.
    Undo,
    /// Redoes the last undone step.
    Redo,
    /// Annule le tour `turn` de l'agent depuis son reçu, s'il est encore au sommet de la pile d'annulation.
    UndoTurn {
        /// Number of the agent turn to undo.
        turn: u32,
    },
    /// The JSON schema of the deck ops.
    Schema,
    /// Registre des widgets du deck ouvert (base, surchargée par son pack).
    Widgets,
    /// Réglages de l'hôte en mode pack (surface ou `null`) : ceux du widget `widget`.
    HostSettings {
        /// Widget being set up; when absent, no settings shown.
        #[serde(default)]
        widget: Option<String>,
    },
    /// In a theme tab, the token surface of its draft (`null` elsewhere).
    ///
    /// `filter` keeps the tokens whose label or path contains it.
    HostTheme {
        /// Text searched for in labels and paths; empty, all tokens.
        #[serde(default)]
        filter: String,
    },
    /// In a theme tab, acts on the draft's token `path` (one undo step).
    ///
    /// `value` is read by `set` only.
    HostToken {
        /// Path of the token in the theme draft.
        path: Vec<String>,
        /// Action on the token: set, restore, remove or clear.
        action: crate::TokenAction,
        /// Value set by `set`; ignored by the other actions.
        #[serde(default)]
        value: Option<serde_json::Value>,
    },
    /// Surface `host-data` (or `null`): the data of chart or table `element`.
    DataPanel {
        /// Id of the slide that holds the element.
        slide: String,
        /// Id of the chart or table.
        element: String,
    },
    /// Applies an edit of the `host-data` surface to `element` (undoable).
    DataEdit {
        /// Id of the slide that holds the element.
        slide: String,
        /// Id of the modified chart or table.
        element: String,
        /// Change sent by the `host-data` surface.
        edit: crate::DataEdit,
    },
    /// Surface `deck-data` (or `null`): the deck's data, their size and views.
    DataList,
    /// The deck's data graph (or `null` in history): data, the slides showing them, reads and shows.
    DataGraph,
    /// The data the deck tab's data canvas `canvas` selects, for the agent's context; answers `null`.
    ///
    /// Sent to the canvas's owner deck tab, not dirty, accepted in history. Refused (`UnknownTab`)
    /// unless `canvas` is that tab's open data canvas, a late one after its close included. Refused whole
    /// (`CanvasSelectionInvalid`, the previous selection kept) for more than `MAX_DATA` ids, an
    /// empty, overlong or invalid id, or one twice. Ignored when `seq` is not above the last one of
    /// `canvas` (as `UiOrder`). No ids clears it.
    CanvasSelect {
        /// The data canvas tab sending it.
        canvas: String,
        /// Grows with each selection this canvas sends.
        seq: u64,
        /// The selected data ids, in the canvas's order.
        data: Vec<String>,
    },
    /// Surface `data-sheet` (or `null`): the rows of `data` from row `offset`, all its columns.
    DataSheet {
        /// Id of the data.
        data: String,
        /// Index of the first row shown.
        offset: usize,
    },
    /// Applies an action of the data panel (one undo step).
    DataAction {
        /// The action.
        action: crate::DataAction,
    },
    /// Surface `host-element` (or `null`): the settings of the element `element`.
    ElementPanel {
        /// Id of the slide that holds the element.
        slide: String,
        /// Id of the element.
        element: String,
    },
    /// Sets the param `key` of `element` (one undo step); `null` removes it.
    ElementParam {
        /// Id of the slide that holds the element.
        slide: String,
        /// Id of the element.
        element: String,
        /// Name of the param.
        key: String,
        /// New value; core checks it against the param's type.
        value: serde_json::Value,
    },
    /// Applies a list change to the param `key` of `element` (one undo step).
    ElementList {
        /// Id of the slide that holds the element.
        slide: String,
        /// Id of the element.
        element: String,
        /// Name of the list param, or `param/item/column` for a nested list.
        key: String,
        /// The change to the list.
        change: oku_slides_core::ListOp,
    },
    /// Binds the list param `key` of `element` to the deck data `data` (one undo step).
    ElementBind {
        /// Id of the slide that holds the element.
        slide: String,
        /// Id of the element.
        element: String,
        /// Name of the list param.
        key: String,
        /// Id of the data.
        data: String,
    },
    /// Change le type d'un graphique ; ses données sont converties. Annulable.
    ChartKind {
        /// Label of the undo step.
        label: String,
        /// Id of the slide that holds the chart.
        slide: String,
        /// Id of the chart.
        element: String,
        /// New series type of the chart.
        kind: oku_slides_chart::SeriesType,
    },
    /// Affiche un graphique en tableau, ou l'inverse, en gardant ses données. Annulable.
    ShowAs {
        /// Label of the undo step.
        label: String,
        /// Id of the slide that holds the element.
        slide: String,
        /// Id of the chart or table.
        element: String,
        /// Widget wanted for this data.
        view: View,
    },
    /// Layouts des packs de layouts épinglés par le deck, rendus avec son thème (`LayoutsView`).
    Layouts,
    /// Packs de la bibliothèque de sorte `kind`, dans leur version courante.
    Packs {
        /// Kind of packs listed: widgets or layouts.
        kind: PackKind,
    },
    /// Enregistre le pack édité dans la version de cette session d'édition.
    ///
    /// `as_new` : une copie (nouvel id).
    SavePack {
        /// Saves a copy under a new id.
        #[serde(default)]
        as_new: bool,
    },
    /// In a theme tab, renames the edited theme in one undo step; an empty name takes back the base's name.
    RenameEditedTheme {
        /// New name of the edited theme.
        name: String,
    },
    /// In a theme tab, the draft extends `extends`, in order (one undo step).
    SetEditedThemeExtends {
        /// Namespaces of the extended themes, in order.
        extends: Vec<Namespace>,
    },
    /// In a theme tab, changes the draft's `extends` by a delta (one undo step).
    ///
    /// Flat: `{cmd: "edit_theme_extends", edit: "add", theme: "<namespace>"}`.
    EditThemeExtends {
        /// The delta: adding, removing or reordering a theme.
        #[serde(flatten)]
        edit: ExtendsEdit,
    },
    /// In a theme tab, saves the draft by the library's draft rule.
    ///
    /// Answers the saved `ThemePin`, or `null` when the draft is unchanged.
    SaveTheme {
        /// Saves a copy under a new id.
        #[serde(default)]
        as_new: bool,
    },
    /// Mode deck : nouvelle version du thème `id` (ops de jetons, nom), que
    /// le deck adopte s'il l'utilise. Répond `EditedTheme`.
    EditTheme {
        /// Id of the modified theme.
        id: Uuid,
        /// New name; when absent, the name stays.
        #[serde(default)]
        name: Option<String>,
        /// Token ops applied to the new version.
        #[serde(default)]
        ops: Vec<crate::TokenOp>,
    },
    /// Supprime un pack de l'utilisateur, toutes versions comprises.
    ///
    /// Refusé sous l'id d'un pack intégré.
    DeletePack {
        /// Id of the deleted pack.
        pack: Uuid,
    },
    /// Slide courante, grille et fantômes de l'interface (gardés pour la reprise).
    ///
    /// Sans `order` (agent, tests) : toujours appliquée.
    Ui {
        /// The interface state to keep, its fields flattened.
        #[serde(flatten)]
        ui: UiState,
        /// Order of the save; one older than a received one is ignored.
        #[serde(default)]
        order: Option<UiOrder>,
    },
    /// Fusionne un autre `.oku-slides.pdf` du même deck. Non annulable.
    Merge {
        /// Deck file to merge.
        path: PathBuf,
    },
    /// Ouvre l'historique sur la dernière version (le deck est mis de côté).
    HistoryOpen,
    /// Montre une version de l'historique (bornée à la dernière).
    HistorySeek {
        /// Step of the version, from `0` to the most recent.
        index: usize,
    },
    /// Ramène le deck à la version montrée (annulable) et ferme l'historique.
    HistoryRestore,
    /// Ferme l'historique et retrouve le deck.
    HistoryClose,
    /// Les versions du deck, dans l'ordre (tableau de `Version`).
    HistoryVersions,
    /// Déplace le fichier du deck : écrit à `path`, supprime l'ancien.
    Move {
        /// New file of the deck.
        path: PathBuf,
    },
    /// Écrit une copie à `path` ; le deck garde son fichier.
    SaveCopy {
        /// File of the copy.
        path: PathBuf,
    },
    /// Statut des fichiers de widgets du pack en cours (tableau de `WidgetStatus`).
    ///
    /// `pack` : en mode deck, l'espace de noms du pack épinglé ; absent, le pack `deck`.
    /// En mode pack, ignoré : c'est toujours le pack édité.
    WidgetStatus {
        /// Namespace of the pinned pack; when absent, the `deck` pack.
        #[serde(default)]
        pack: Option<Namespace>,
    },
    /// Source d'un fichier de widget du pack en cours (`pack` : voir `WidgetStatus`).
    WidgetSource {
        /// Namespace of the pack (see `WidgetStatus`).
        #[serde(default)]
        pack: Option<Namespace>,
        /// Name of the widget file.
        name: String,
    },
    /// Crée ou remplace un fichier de widget ; une source vide le supprime (`WidgetChange`).
    ///
    /// `pack` : voir `WidgetStatus` ; le pack `deck` est créé à la première écriture.
    SetWidget {
        /// Namespace of the pack (see `WidgetStatus`).
        #[serde(default)]
        pack: Option<Namespace>,
        /// Name of the widget file.
        name: String,
        /// New Typst source; when empty, the file is deleted.
        source: String,
    },
    /// Writes the edit or use guide of the edited pack or theme; empty text clears it.
    SetGuide {
        /// Which guide.
        which: GuideKind,
        /// New text; when empty, the guide is cleared.
        text: String,
    },
    /// Approves the guides of these received versions for good.
    ApproveGuides {
        /// The versions approved.
        versions: Vec<VersionRef>,
    },
    /// Adds these received versions to the library and approves their guides, as the user validated.
    AcceptReceived {
        /// The versions validated.
        versions: Vec<VersionRef>,
    },
    /// Puts the review of these received versions off for this tab; the deck asks again when reopened.
    LaterReceived {
        /// The versions set aside.
        versions: Vec<VersionRef>,
    },
    /// Lists the deck's knowledge files awaiting approval (`KnowledgeReview`).
    KnowledgeReview,
    /// Reads a knowledge file's text for review, approved or not, with its hash.
    KnowledgeText {
        /// The file's id.
        id: String,
    },
    /// Approves these knowledge files for the texts their hashes name; all or none.
    ApproveKnowledge {
        /// The files approved.
        files: Vec<KnowledgeApproval>,
    },
    /// Lists every knowledge file, for the knowledge tab (`KnowledgeTree`).
    KnowledgeTree,
    /// Reads a knowledge file for the knowledge tab: header, body and cited images.
    KnowledgePage {
        /// The file's id.
        id: String,
    },
    /// Reads an image an approved knowledge file cites, as base64.
    KnowledgeAsset {
        /// The file's id.
        id: String,
        /// The image's asset id (`sha256:<hex>`).
        asset: String,
    },
    /// Supprime un fichier de widget ; refusé s'il est utilisé par un modèle ou le deck.
    RemoveWidget {
        /// Namespace of the pack (see `WidgetStatus`).
        #[serde(default)]
        pack: Option<Namespace>,
        /// Name of the deleted widget file.
        name: String,
    },
    /// Renomme un fichier de widget dans la version éditée.
    RenameWidget {
        /// Namespace of the pack (see `WidgetStatus`).
        #[serde(default)]
        pack: Option<Namespace>,
        /// Current name of the widget file.
        from: String,
        /// New name of the widget file.
        to: String,
    },
    /// Copies a widget file under a new name, right after the original in the pile.
    DuplicateWidget {
        /// Namespace of the pack (see `WidgetStatus`).
        #[serde(default)]
        pack: Option<Namespace>,
        /// Name of the copied widget file.
        from: String,
        /// Name of the copy; the first free `<from>-N` when absent.
        #[serde(default)]
        to: Option<String>,
    },
    /// Sets the order of the pack's items: every item listed once.
    ReorderWidgets {
        /// Namespace of the pack (see `WidgetStatus`).
        #[serde(default)]
        pack: Option<Namespace>,
        /// The item names, in their new order.
        order: Vec<String>,
    },
    /// Aperçu SVG d'un widget seul (`WidgetPreview`), aux valeurs d'exemple
    /// du widget ; `params` les complète (`pack` : voir `WidgetStatus`).
    PreviewWidget {
        /// Namespace of the pack (see `WidgetStatus`).
        #[serde(default)]
        pack: Option<Namespace>,
        /// Name of the shown widget.
        name: String,
        /// Values that replace the example ones, by parameter.
        #[serde(default)]
        params: serde_json::Map<String, serde_json::Value>,
        /// The element's share of the grid; full by default.
        #[serde(default)]
        span: PreviewSpan,
    },
    /// Règle une valeur d'exemple du widget `name` ; `null` ou la valeur neutre
    /// l'effacent, un texte vidé reste vide (mode pack, dans le pack).
    SetExampleValue {
        /// Name of the widget.
        name: String,
        /// Name of the parameter being set.
        param: String,
        /// New example value; `null` clears it.
        value: serde_json::Value,
    },
    /// Change la liste `param` des valeurs d'exemple ; sans valeur gardée, elle
    /// part des items par défaut du schéma (mode pack).
    EditExampleList {
        /// Name of the widget.
        name: String,
        /// Name of the list parameter.
        param: String,
        /// Change to the list: inserting, removing or moving an item.
        change: oku_slides_core::ListOp,
    },
    /// Pins `version` of `pack` if it is current and newer than the deck's.
    UsePackVersion {
        /// The pack the deck pins.
        pack: Uuid,
        /// The version offered when the pack tab closed.
        version: oku_slides_core::PackVersion,
        /// The deck the offer named; another deck in this tab refuses.
        deck_uid: String,
    },
    /// Switches from `from` to `version` of its copy `pack`, if the offer holds.
    UsePackCopy {
        /// The original pack the deck pins.
        from: Uuid,
        /// The copy a pack tab saved.
        pack: Uuid,
        /// The copy's version offered when the pack tab closed.
        version: oku_slides_core::PackVersion,
        /// The deck the offer named; another deck in this tab refuses.
        deck_uid: String,
    },
    /// Pins `version` of the deck's active theme `theme`, if the offer still holds.
    UseThemeVersion {
        /// The deck's active theme.
        theme: Uuid,
        /// The version offered when the theme tab closed.
        version: oku_slides_core::PackVersion,
        /// The deck the offer named; another deck in this tab refuses.
        deck_uid: String,
    },
}

/// What `Session::prepare` decided for a request: whether it changes the session state, and its
/// documents.
pub(crate) struct Prepared {
    changes: bool,
    documents: bool,
}

fn json(v: &(impl Serialize + ?Sized)) -> Result<String> {
    Ok(serde_json::to_string(v).context(ResponseSnafu)?)
}

impl Session {
    /// Slide `id` as the agent reads it, as JSON ([`SlideView::for_agent`]).
    ///
    /// # Errors
    ///
    /// Fails like `handle(Request::Slide)`: the tab's gates (`prepare`) first, then `NoSlide`.
    pub fn agent_slide(&mut self, id: &str) -> Result<String> {
        self.prepare(&Request::Slide { id: id.to_owned() })?;
        json(&self.slide(id)?.for_agent())
    }

    /// Handles a request from the interface and returns the response, as JSON.
    ///
    /// # Errors
    ///
    /// Fails if the request is rejected (mode, validation, file, rendering) or if the response does
    /// not serialize (`Response`).
    #[expect(clippy::too_many_lines, reason = "dispatch: one arm per Request variant")]
    pub fn handle(&mut self, req: Request) -> Result<String> {
        let Prepared { changes, documents } = self.prepare(&req)?;
        match req {
            // Another tab may have written the library: the deck's badge recounts, without adopting.
            Request::Snapshot if matches!(self.mode, Mode::Deck) => self.refresh_pack_updates_if_pins_changed(),
            Request::Snapshot => {}
            Request::Slide { id } => return json(&self.slide(&id)?),
            Request::Search { query } => return json(&self.search(&query)),
            Request::Svg { id } => return json(&*self.svg(&id)?),
            Request::HostSettings { widget } => return json(&self.host_settings(widget.as_deref())),
            Request::HostTheme { filter } => return json(&self.host_theme(&filter)?),
            Request::DataPanel { slide, element } => return json(&self.data_panel(&slide, &element)),
            Request::DataList => return json(&self.data_list_surface()),
            Request::DataGraph => return json(&self.data_graph()),
            Request::CanvasSelect { canvas, seq, data } => {
                self.canvas_select(canvas, seq, data)?;
                return json(&());
            }
            Request::DataSheet { data, offset } => {
                return json(&self.data_sheet(&data, offset).and_then(crate::data_list::SheetRead::surface));
            }
            Request::ElementPanel { slide, element } => return json(&self.element_panel(&slide, &element)),
            Request::Schema => return json(&oku_slides_core::ops_schema().context(ResponseSnafu)?),
            Request::Widgets => return json(&*self.registry),
            Request::Layouts => return json(&self.layouts_view()?),
            Request::Packs { kind } => return json(&self.library.packs(kind)),
            Request::WidgetStatus { pack } => return json(&self.widget_status(pack.as_ref())?),
            Request::WidgetSource { pack, name } => return json(&self.widget_source(pack.as_ref(), &name)?),
            Request::SetWidget { pack, name, source } => {
                let change = self.set_widget(pack.as_ref(), &name, source)?;
                self.noted_user_write(&name, change.saved);
                self.persist(true);
                return json(&change);
            }
            Request::SetGuide { which, text } => {
                self.set_guide(which, text)?;
                self.note(format!("user edited the {} guide", which.as_str()));
            }
            Request::ApproveGuides { versions } => self.approve_guides(&versions)?,
            Request::AcceptReceived { versions } => self.accept_received(&versions)?,
            Request::LaterReceived { versions } => self.put_off_received(&versions),
            Request::KnowledgeReview => return json(&self.knowledge_review()?),
            Request::KnowledgeText { id } => return json(&self.knowledge_text(&id)?),
            Request::ApproveKnowledge { files } => self.approve_knowledge(&files)?,
            Request::KnowledgeTree => return json(&self.knowledge_tree()?),
            Request::KnowledgePage { id } => return json(&self.knowledge_page(&id)?),
            Request::KnowledgeAsset { id, asset } => return json(&self.knowledge_asset(&id, &asset)?),
            Request::RemoveWidget { pack, name } => {
                let statuses = self.remove_widget(pack.as_ref(), &name)?;
                self.persist(true);
                return json(&statuses);
            }
            Request::RenameWidget { pack, from, to } => {
                let statuses = self.rename_widget(pack.as_ref(), &from, &to)?;
                self.persist(true);
                return json(&statuses);
            }
            Request::DuplicateWidget { pack, from, to } => {
                let copy = self.duplicate_widget(pack.as_ref(), &from, to.as_deref())?;
                self.persist(true);
                return json(&copy);
            }
            Request::ReorderWidgets { pack, order } => {
                let statuses = self.reorder_widgets(pack.as_ref(), &order)?;
                self.persist(true);
                return json(&statuses);
            }
            // `apply` (adoption par le deck) écrit son état de reprise.
            Request::EditTheme { id, name, ops } => return json(&self.edit_theme(id, name, ops)?),
            Request::PreviewWidget { pack, name, params, span } => {
                return json(&self.preview_widget(pack.as_ref(), &name, &params, PreviewFormat::Svg, span)?);
            }
            Request::DeletePack { pack } => return json(&self.delete_pack(pack)?),
            Request::Save { path, overwrite } => {
                self.save_checked(path.as_deref(), overwrite)?;
            }
            Request::Move { path } => self.move_to(&path)?,
            Request::SaveCopy { path } => self.save_copy(&path)?,
            Request::Merge { path } => {
                self.merge_file(&path)?;
            }
            Request::Apply { label, ops, merge } => self.apply_folding(&label, ops, merge.as_deref())?,
            Request::AddImages { label, images, ops } => self.add_images(&label, &images, ops)?,
            Request::SetPreviewTheme { theme } => self.set_preview_theme(&theme)?,
            Request::HostToken { path, action, value } => self.host_token(path, action, value)?,
            Request::SetExampleValue { name, param, value } => {
                self.set_example_values(&name, serde_json::Map::from_iter([(param, value)]))?;
            }
            Request::EditExampleList { name, param, change } => {
                self.edit_example_list(&name, &param, change)?;
            }
            Request::DataEdit { slide, element, edit } => self.data_edit(slide, &element, edit)?,
            Request::DataAction { action } => self.data_action(action)?,
            Request::ElementParam { slide, element, key, value } => {
                self.element_param(&slide, &element, &key, value)?;
            }
            Request::ElementList { slide, element, key, change } => {
                self.element_list(&slide, &element, &key, change)?;
            }
            Request::ElementBind { slide, element, key, data } => {
                self.element_bind(&slide, &element, &key, &data)?;
            }
            Request::ChartKind { label, slide, element, kind } => self.set_chart_kind(&label, slide, &element, kind)?,
            Request::ShowAs { label, slide, element, view } => self.show_as(&label, slide, &element, view)?,
            Request::Undo => self.undo()?,
            Request::Redo => self.redo()?,
            Request::UndoTurn { turn } => self.undo_agent_turn(turn)?,
            Request::SavePack { as_new } => {
                self.save_pack(as_new)?;
                self.mark_due();
            }
            Request::RenameEditedTheme { name } => self.rename_edited_theme(&name)?,
            Request::SetEditedThemeExtends { extends } => self.set_edited_theme_extends(extends)?,
            Request::EditThemeExtends { edit } => self.edit_theme_extends(edit)?,
            // `save_theme` persists the tab's state itself.
            Request::SaveTheme { as_new } => return json(&self.save_theme(as_new)?),
            Request::Ui { ui, order } => self.keep_ui(ui, order),
            Request::HistoryOpen => self.history_open()?,
            Request::HistorySeek { index } => self.history_seek(index)?,
            Request::HistoryRestore => self.history_restore()?,
            Request::HistoryClose => self.history_close()?,
            Request::HistoryVersions => return json(self.history_versions()?),
            Request::UsePackVersion { pack, version, deck_uid } => self.use_pack_version(pack, &version, &deck_uid)?,
            Request::UsePackCopy { from, pack, version, deck_uid } => {
                self.use_pack_copy(from, pack, &version, &deck_uid)?;
            }
            Request::UseThemeVersion { theme, version, deck_uid } => {
                self.use_theme_version(theme, &version, &deck_uid)?;
            }
        }
        self.finish(Prepared { changes, documents })
    }

    /// The checks and bookkeeping before `req`, and what to do after it.
    pub(crate) fn prepare(&mut self, req: &Request) -> Result<Prepared> {
        if matches!(self.mode, Mode::Pack { .. })
            && matches!(
                req,
                Request::Save { .. }
                    | Request::EditTheme { .. }
                    | Request::Merge { .. }
                    | Request::Move { .. }
                    | Request::SaveCopy { .. }
            )
        {
            return EditingPackSnafu.fail()?;
        }
        if matches!(self.mode, Mode::History { .. }) && (req.edits() || req.reviews_deck_knowledge()) {
            return InHistorySnafu.fail()?;
        }
        // A theme tab takes only its draft's requests; the draft's only fit there.
        self.ensure_fits(req)?;
        // Help neither changes the deck nor opens a history.
        if self.help().is_some() && (req.edits() || matches!(req, Request::HistoryOpen)) {
            return ReadOnlySnafu.fail()?;
        }
        // An editor without its pack's or theme's lease takes it before writing, or is refused.
        if req.writes_edited_draft() {
            self.ensure_pack_lease()?;
            self.ensure_theme_lease()?;
        }
        // Commands change the session and answer its new state; queries answer what they read.
        // Everything but reading the snapshot changes the state; `ui` leaves the documents alone;
        // `apply` already writes its own resume state (the agent also calls it outside `handle`),
        // no need to redo it. The history leaves the deck set aside alone, but `HistoryRestore`.
        let (changes, documents) = (
            !matches!(
                req,
                Request::Snapshot
                    | Request::Apply { .. }
                    | Request::AddImages { .. }
                    | Request::SetPreviewTheme { .. }
                    | Request::SetEditedThemeExtends { .. }
                    | Request::EditThemeExtends { .. }
                    | Request::RenameEditedTheme { .. }
                    | Request::HostToken { .. }
                    | Request::DataEdit { .. }
                    | Request::DataAction { .. }
                    | Request::ElementParam { .. }
                    | Request::ElementList { .. }
                    | Request::ElementBind { .. }
                    | Request::UsePackVersion { .. }
                    | Request::UsePackCopy { .. }
                    | Request::UseThemeVersion { .. }
                    | Request::SaveTheme { .. }
                    | Request::ApproveGuides { .. }
                    | Request::AcceptReceived { .. }
                    | Request::LaterReceived { .. }
                    | Request::KnowledgeReview
                    | Request::KnowledgeText { .. }
                    | Request::ApproveKnowledge { .. }
                    | Request::KnowledgeTree
                    | Request::KnowledgePage { .. }
                    | Request::KnowledgeAsset { .. }
            ),
            !matches!(
                req,
                Request::Snapshot
                    | Request::Ui { .. }
                    | Request::HistoryOpen
                    | Request::HistorySeek { .. }
                    | Request::HistoryClose
            ),
        );
        // An edit, even a refused one, makes an agent's close decision stale (`dirty_revision`).
        if req.changes_deck() {
            self.note_edit();
        }
        // The deck mode's widget session ends at the first other change.
        if req.ends_widget_session() {
            self.end_widget_session();
        }
        // A theme may have been saved elsewhere (another tab): read again on a snapshot request.
        if matches!(req, Request::Snapshot | Request::SetPreviewTheme { .. }) {
            self.theme_list = self.themes.themes();
        }
        Ok(Prepared { changes, documents })
    }

    /// Persists what `prepared` says changed, then answers the snapshot.
    pub(crate) fn finish(&mut self, Prepared { changes, documents }: Prepared) -> Result<String> {
        if changes {
            self.persist(documents);
        }
        let out = json(&self.snapshot())?;
        // A notice shows once: the shown document's was just sent, it will not be again.
        // (One of a deck set aside, if any, is not shown yet: it stays.)
        self.doc.notice = None;
        self.doc.disk_replaced = false;
        Ok(out)
    }

    /// Garde l'état d'interface reçu, sauf s'il est plus ancien (même page, `seq` inférieur ou égal)
    /// que le dernier gardé : une sauvegarde partie avant peut arriver après (t-674).
    fn keep_ui(&mut self, ui: UiState, order: Option<UiOrder>) {
        if let (Some(new), Some(last)) = (&order, &self.ui_order)
            && new.page == last.page
            && new.seq <= last.seq
        {
            return;
        }
        if order.is_some() {
            self.ui_order = order;
        }
        self.ui = ui.sanitized(matches!(self.mode, Mode::Pack { .. }));
    }
}

#[cfg(test)]
#[path = "request_tests.rs"]
mod request_tests;
