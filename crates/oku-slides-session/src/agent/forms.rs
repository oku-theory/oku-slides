//! Formes de surface de l'agent : arguments des outils `ask_*` / `show_*`
//! et leur composition en messages A2UI (catalogue v3).
//!
//! Actions renvoyées par l'interface : `choose {choice}`, `confirm
//! {confirmed}`, `permission {index}`, `rewrite {kept, text}`, `param
//! {field, value}` (`param {field, change}` pour une liste), `variant
//! {index}`, `dismiss`, `answer {text}` (réponse dictée à une question en
//! attente).

use std::collections::BTreeMap;

use oku_slides_a2ui::{
    Action, CellRef, ChoiceOption, ColumnKind, Component, ComponentKind, DataChoice, Dynamic, ListColumn, ListData,
    ServerBody, ServerMessage, TextVariant,
};
use oku_slides_core::{Op, Paragraph, paragraphs_to_markdown};
use oku_slides_i18n::Localizer;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

pub use super::forms_confirm::{HEARD, PermissionChoice, PermissionKind, confirm, permission};

/// Where the interface places a surface.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Place {
    /// A card anchored under an element of the slide.
    Sheet,
    /// In the agent thread: in its turn, or at the dock while live.
    Thread,
    /// A drawer under the stage (variants).
    Drawer,
    /// A modal window (confirmation, permission).
    Modal,
    /// Popover next to the button that opens it.
    Popover,
    /// In the inspector, opened from its chip in the thread.
    Inspector,
}

/// Une surface prête à afficher : ses messages A2UI et sa place.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Surface {
    /// A2UI id of the surface, unique within the session.
    pub id: String,
    /// Where the interface displays it.
    pub place: Place,
    /// Element to anchor a card under; without it, no anchor.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub anchor: Option<Anchor>,
    /// Le tour qui l'a créée (surfaces du fil) ; le hub la remplit.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub turn: Option<u32>,
    /// Vivante : dans le dock, elle attend ou agit encore ; figée : dans son tour.
    pub live: bool,
    /// Une question (`ask_*`, confirmation, permission) : elle attend la réponse de
    /// l'utilisateur. Sa version figée (question répondue) n'en est plus une.
    pub question: bool,
    /// A2UI messages that build the surface, in sending order.
    pub messages: Vec<ServerMessage>,
}

impl Surface {
    /// Change une valeur racine du modèle de données (`f0`, `choice`…).
    ///
    /// Sert à garder la copie de l'hôte à jour quand l'interface a déjà
    /// changé la sienne (un réglage de surface), pour une resynchronisation.
    pub fn set_value(&mut self, key: &str, value: &Value) {
        for m in &mut self.messages {
            if let ServerBody::UpdateDataModel(u) = &mut m.body
                && u.path.is_none()
                && let Some(Value::Object(root)) = &mut u.value
            {
                root.insert(key.to_owned(), value.clone());
            }
        }
    }
}

/// The field or element under which to show a card.
///
/// It comes from the agent: the session resolves it against the active deck
/// (`Session::check_anchor`) before any surface.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Anchor {
    /// Id of the slide that holds the targeted object.
    pub slide: String,
    /// The targeted object: an element of this slide (its id), or the slide itself.
    ///
    /// Give the slide's own id for one of its fields.
    pub owner: String,
    /// A text parameter of `owner` (see `widgets`), by its name.
    ///
    /// Required when `owner` is the slide. Without it: the whole element.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub field: Option<String>,
}

/// `ask_choice`: a question and its options; the tool returns the chosen option.
#[derive(Debug, Clone, PartialEq, Deserialize, JsonSchema)]
pub struct AskChoice {
    /// The question, short, in the user's language.
    pub question: String,
    /// 2 to 6 options.
    pub options: Vec<ChoiceOption>,
    /// Element concerned: the question shows under it; otherwise in the thread.
    #[serde(default)]
    pub anchor: Option<Anchor>,
}

/// Une question du fil, répondue ou annulée : sa question et la réponse, figées.
pub fn frozen_choice(id: &str, question: &str, answer: Option<&str>, l: &Localizer) -> Surface {
    let said = match answer {
        Some(a) => l.tr_with("agent-choice-answered", &[("answer", a.into())]),
        None => l.tr("agent-choice-cancelled"),
    };
    let components = vec![
        Component::card("root", "body"),
        Component::column("body", &["question", "answer"]),
        Component::text("question", question.to_owned(), Some(TextVariant::Caption)),
        Component::text("answer", said, Some(TextVariant::Body)),
    ];
    let mut s = surface(id, Place::Thread, None, components, json!({}));
    s.live = false;
    s
}

/// `ask_confirm`: yes or no.
#[derive(Debug, Clone, PartialEq, Deserialize, JsonSchema)]
pub struct AskConfirm {
    /// The question asked, in the user's language.
    pub message: String,
    /// Destructive action: the button says so.
    #[serde(default)]
    pub danger: bool,
}

/// `ask_rewrite`: 2 or 3 rewrites of a text; the one picked is applied.
#[derive(Debug, Clone, PartialEq, Deserialize, JsonSchema)]
pub struct AskRewrite {
    /// Id of the slide that holds the text.
    pub slide: String,
    /// The object that holds the text: an element of this slide (its id), or the slide itself.
    ///
    /// Give the slide's own id for one of its fields.
    pub owner: String,
    /// The text parameter of `owner` to rewrite (see `widgets`).
    ///
    /// Required when `owner` is the slide. Without it: the element's first `rich` parameter.
    #[serde(default)]
    pub field: Option<String>,
    /// 2 or 3 proposals; one line per paragraph, `- ` for a bullet.
    pub proposals: Vec<String>,
}

/// Kind of a `show_params` field.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum FieldKind {
    /// Integer set with buttons, between rounded `min` and `max` (1 and 24 by default).
    Stepper,
    /// Number set with a slider between `min` and `max`, in steps of `step`.
    Slider,
    /// Hexadecimal color, with the theme palette as shortcuts.
    Color,
    /// One value among `options`.
    Select,
    /// On or off: `value` is a boolean.
    Switch,
    /// Plain text, without formatting.
    Text,
    /// Rich text: paragraphs, shown as editing markdown.
    Rich,
    /// List of items, edited as a table: `value` = items.
    ///
    /// Host settings only: absent from the tools' schema, refused by `show_params`.
    #[schemars(skip)]
    List,
}

/// A `show_params` field and the op it applies.
#[derive(Debug, Clone, PartialEq, Deserialize, JsonSchema)]
pub struct ParamField {
    /// Field label, in the user's language.
    pub label: String,
    /// Kind of field, which sets its control.
    pub kind: FieldKind,
    /// Current value.
    pub value: Value,
    /// A deck op where the string `"$value"` is replaced by the chosen value.
    pub op_template: Value,
    /// Lower bound of a `stepper` or a `slider`.
    ///
    /// When absent, it is 1 for a `stepper` and 0 for a `slider`.
    #[serde(default)]
    pub min: Option<f64>,
    /// Upper bound of a `stepper` or a `slider`.
    ///
    /// When absent, it is 24 for a `stepper` and 100 for a `slider`.
    #[serde(default)]
    pub max: Option<f64>,
    /// Step of a `slider`; ignored elsewhere.
    #[serde(default)]
    pub step: Option<f64>,
    /// Options of a `select` field.
    #[serde(default)]
    pub options: Vec<ChoiceOption>,
    /// Columns of a `list` field (host settings).
    #[serde(default)]
    #[schemars(skip)]
    pub columns: Vec<ListColumn>,
    /// Name of one item of a `list` field ("step"); without it, the generic name.
    #[serde(default)]
    #[schemars(skip)]
    pub item_label: Option<String>,
    /// One line of help under the field (host settings).
    #[serde(default)]
    #[schemars(skip)]
    pub help: Option<String>,
}

/// `show_params`: a surface of settings that apply at once.
#[derive(Debug, Clone, PartialEq, Deserialize, JsonSchema)]
pub struct ShowParams {
    /// Surface title, in the user's language.
    pub title: String,
    /// Slide being set: the surface goes away if the slide is deleted.
    pub slide: String,
    /// 1 to 8 fields.
    pub fields: Vec<ParamField>,
}

/// A variant: a label and the ops that produce it.
#[derive(Debug, Clone, PartialEq, Deserialize, JsonSchema)]
pub struct Variant {
    /// Short label of the variant, in the user's language.
    pub label: String,
    /// Deck ops applied to the slide to produce the variant: the same ops as `apply`'s `ops`.
    // Parsed as `Op`s, but the schema only names them: repeating `apply`'s op schema here
    // cost about 9k tokens on every model call (t-1976).
    #[schemars(with = "Vec<serde_json::Map<String, serde_json::Value>>")]
    pub ops: Vec<Op>,
}

/// `show_variants`: 2 to 4 rendered variants of a slide; the chosen one is applied.
#[derive(Debug, Clone, PartialEq, Deserialize, JsonSchema)]
pub struct ShowVariants {
    /// Id of the slide the variants derive from.
    pub slide: String,
    /// 2 to 4 variants of this slide.
    pub variants: Vec<Variant>,
}

/// Bounds `(min, max)` on the number of `ask_choice` options.
pub const CHOICES: (usize, usize) = (2, 6);
/// Bounds `(min, max)` on the number of `ask_rewrite` proposals.
pub const PROPOSALS: (usize, usize) = (2, 3);
/// Bounds `(min, max)` on the number of `show_variants` variants.
pub const VARIANTS: (usize, usize) = (2, 4);
/// Bounds `(min, max)` on the number of `show_params` fields.
pub const FIELDS: (usize, usize) = (1, 8);
/// Plafond du nombre d'options d'un champ `select` (large : une liste vide reste permise).
pub const SELECT_OPTIONS_MAX: usize = 100;
/// Bornes du nombre d'opérations d'une variante (contre un lot démesuré venant de l'agent).
pub const OPS: (usize, usize) = (1, 50);
/// Lower bound of a `Slider` without `min`, passed to the component by `field_components`.
///
/// Shared with `variants::check_field`, which validates the same bounds as those rendered.
pub(crate) const SLIDER_DEFAULT_MIN: f64 = 0.0;
/// Upper bound of a `Slider` without `max`; see `SLIDER_DEFAULT_MIN`.
pub(crate) const SLIDER_DEFAULT_MAX: f64 = 100.0;
/// Lower bound of a `Stepper` without `min`, passed to the component by `field_components`.
///
/// Equal to `STEPPER_DEFAULT_MIN` in `ui/src/a2ui/catalog.tsx`, the UI's own fallback.
pub(crate) const STEPPER_DEFAULT_MIN: f64 = 1.0;
/// Upper bound of a `Stepper` without `max`; see `STEPPER_DEFAULT_MIN`.
pub(crate) const STEPPER_DEFAULT_MAX: f64 = 24.0;
/// Largest integer a JavaScript number holds exactly (`Number.MAX_SAFE_INTEGER`).
pub(crate) const JS_MAX_SAFE_INTEGER: u64 = (1 << 53) - 1;

/// Integer bounds a `Stepper` field sends, defaults applied for a missing one.
///
/// Single source for `field_components` (what is rendered) and `variants::check_field` (what is
/// validated). Out-of-range values saturate to `i64` bounds; validation refuses them.
pub(crate) fn stepper_bounds(f: &ParamField) -> (i64, i64) {
    let round = oku_slides_core::num::round_i64;
    (round(f.min.unwrap_or(STEPPER_DEFAULT_MIN)), round(f.max.unwrap_or(STEPPER_DEFAULT_MAX)))
}

/// Surface : création, composants, modèle de données.
pub(crate) fn surface(
    id: &str,
    place: Place,
    anchor: Option<Anchor>,
    components: Vec<Component>,
    data: Value,
) -> Surface {
    Surface {
        id: id.to_owned(),
        place,
        anchor,
        turn: None,
        live: true,
        question: false,
        messages: vec![
            ServerMessage::create_surface(id),
            ServerMessage::update_components(id, components),
            ServerMessage::set_data_model(id, data),
        ],
    }
}

/// Surface `id` of a chart's or a table's data: a title, then `data` (`ChartData` or
/// `TableData`), whose edit is written at `/edit`.
pub(crate) fn data_surface(id: &str, title: String, data: ComponentKind) -> Surface {
    let components = vec![
        Component::column("root", &["title", "data"]),
        Component::text("title", title, Some(TextVariant::H4)),
        Component::new("data", data),
    ];
    surface(id, Place::Thread, None, components, json!({ "edit": null }))
}

/// `s`, marquée comme une question (elle attend la réponse de l'utilisateur).
pub(crate) fn question(mut s: Surface) -> Surface {
    s.question = true;
    s
}

pub(crate) fn lit(v: Value) -> Dynamic<Value> {
    Dynamic::Literal(v)
}

/// `ask_choice` : pastilles ; fiche si ancrée, sinon dans le fil.
pub fn choice(id: &str, spec: &AskChoice, l: &Localizer) -> Surface {
    let components = vec![
        Component::card("root", "body"),
        Component::column("body", &["question", "options", "cancel"]),
        Component::text("question", spec.question.clone(), Some(TextVariant::H4)),
        Component::new(
            "options",
            ComponentKind::ChoiceChips {
                options: spec.options.clone(),
                value: Dynamic::path("/choice"),
                action: Some(Action::event("choose", [("choice", Dynamic::path("/choice"))])),
            },
        ),
        Component::button("cancel", l.tr("agent-surface-cancel"), false, Action::named("dismiss")),
    ];
    let place = if spec.anchor.is_some() { Place::Sheet } else { Place::Thread };
    question(surface(id, place, spec.anchor.clone(), components, json!({ "choice": "" })))
}

/// `ask_rewrite` : l'original et les propositions, différences surlignées.
pub(crate) fn rewrite(id: &str, spec: &AskRewrite, original: &str, l: &Localizer) -> Surface {
    let mut body: Vec<String> = vec!["title".into()];
    let mut components = vec![Component::text("title", l.tr("agent-surface-rewrite"), Some(TextVariant::H4))];
    for (i, proposal) in spec.proposals.iter().enumerate() {
        let (diff, pick) = (format!("diff-{i}"), format!("pick-{i}"));
        components.push(Component::new(
            &diff,
            ComponentKind::DiffText { segments: super::diff::diff_words(original, proposal) },
        ));
        let label = l.tr_with("agent-surface-pick", &[("n", (i + 1).into())]);
        let action = Action::event("rewrite", [("kept", lit(json!(i))), ("text", lit(json!(proposal)))]);
        components.push(Component::button(&pick, label, i == 0, action));
        body.extend([diff, pick]);
    }
    let keep = Action::event("rewrite", [("kept", lit(json!("original"))), ("text", lit(json!(original)))]);
    components.push(Component::button("keep", l.tr("agent-surface-keep"), false, keep));
    let edited = Action::event("rewrite", [("kept", lit(json!("edited"))), ("text", Dynamic::path("/draft"))]);
    components.push(Component::new(
        "edit",
        ComponentKind::TextField {
            label: Dynamic::Literal(l.tr("agent-surface-edit")),
            help: None,
            value: Dynamic::path("/draft"),
            action: Some(edited),
        },
    ));
    body.extend(["keep".into(), "edit".into()]);
    let refs: Vec<&str> = body.iter().map(String::as_str).collect();
    components.insert(0, Component::column("body", &refs));
    components.insert(0, Component::card("root", "body"));
    let anchor = Anchor { slide: spec.slide.clone(), owner: spec.owner.clone(), field: spec.field.clone() };
    let draft = spec.proposals.first().cloned().unwrap_or_default();
    question(surface(id, Place::Sheet, Some(anchor), components, json!({ "draft": draft })))
}

/// Clé du champ `i` d'une surface `show_params` dans son modèle de données.
#[must_use]
pub fn param_key(i: usize) -> String {
    format!("f{i}")
}

/// The data a bound list field shows, as its header (host settings).
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ListHeader {
    /// The field's key, as in [`FormExtras::keys`].
    pub key: String,
    /// The data's name, unique in the deck.
    pub name: String,
    /// The views that show the data, as labels: the first `ListData::VIEWS_MAX`.
    pub views: Vec<String>,
    /// How many views show the data, `views` past its cap included.
    pub view_count: u32,
    /// The data the list can switch to, the current one included.
    pub choices: Vec<DataChoice>,
    /// A query's result: the items are shown, not edited.
    pub read_only: bool,
    /// The cells their field refuses: the first `ListData::INVALID_MAX`.
    pub invalid: Vec<CellRef>,
    /// How many cells their field refuses, `invalid` past its cap included.
    pub invalid_count: u32,
    /// The raw text of refused rich cells: the markdown the parser refused, shown whole for
    /// editing.
    pub invalid_text: RefusedText,
}

/// The raw text of a list's refused rich cells, by row then field.
pub(crate) type RefusedText = BTreeMap<String, BTreeMap<String, String>>;

/// Host settings extras: field keys, list headers, read-only lines, the close button.
pub(crate) struct FormExtras<'a> {
    /// Clé de chaque champ, même ordre que les champs ; vide : pas de clé.
    pub keys: &'a [String],
    /// The header of each bound list field, by key.
    pub lists: &'a [ListHeader],
    /// Lignes en légende, après les champs.
    pub notes: &'a [String],
    /// Bouton « × » (`dismiss`).
    pub closable: bool,
}

/// `show_params` : surface ; chaque champ `f<i>` envoie `param {field, value}`.
pub(crate) fn params(id: &str, spec: &ShowParams, palette: &[String], l: &Localizer) -> Surface {
    params_with(id, spec, &FormExtras { keys: &[], lists: &[], notes: &[], closable: true }, palette, l)
}

/// `show_params` avec les extras de l'hôte : l'action d'un champ porte aussi
/// `key` quand `extras.keys` en donne une.
///
/// Ne lit ni `spec.slide` ni les `op_template` : les réglages de l'hôte en ont des vides.
pub(crate) fn params_with(
    id: &str,
    spec: &ShowParams,
    extras: &FormExtras<'_>,
    palette: &[String],
    l: &Localizer,
) -> Surface {
    let mut body: Vec<String> = vec!["title".into()];
    let mut components = vec![Component::text("title", spec.title.clone(), Some(TextVariant::H4))];
    let mut data = serde_json::Map::new();
    for (i, f) in spec.fields.iter().enumerate() {
        let key = param_key(i);
        let mut context = vec![("field", lit(json!(i)))];
        if let Some(k) = extras.keys.get(i) {
            context.push(("key", lit(json!(k))));
        }
        let header = extras.keys.get(i).and_then(|k| extras.lists.iter().find(|h| &h.key == k));
        let event = FieldEvent { name: "param", context };
        let invalid_text = header.map(|h| &h.invalid_text);
        let (mut component, entries) = field_components(&key, f, &event, palette, invalid_text);
        if let (Some(h), ComponentKind::ListTable { data, action, .. }) = (header, &mut component.kind) {
            // A query's items are shown only: no change can be sent.
            if h.read_only {
                *action = None;
            }
            *data = Some(ListData {
                name: h.name.clone(),
                views: h.views.clone(),
                view_count: h.view_count,
                choices: h.choices.clone(),
                read_only: h.read_only,
                invalid: h.invalid.clone(),
                invalid_count: h.invalid_count,
                bind_action: FieldEvent { name: "bind", context: event.context.clone() }
                    .action("data", &format!("/{key}-change")),
            });
        }
        components.push(component);
        data.extend(entries);
        body.push(key.clone());
    }
    for (i, note) in extras.notes.iter().enumerate() {
        let nid = format!("note-{i}");
        components.push(Component::text(&nid, note.clone(), Some(TextVariant::Caption)));
        body.push(nid);
    }
    if extras.closable {
        components.push(Component::button("close", l.tr("agent-surface-close"), false, Action::named("dismiss")));
        body.push("close".into());
    }
    let refs: Vec<&str> = body.iter().map(String::as_str).collect();
    components.insert(0, Component::column("body", &refs));
    components.insert(0, Component::card("root", "body"));
    surface(id, Place::Thread, None, components, Value::Object(data))
}

/// L'évènement d'un champ et son contexte fixe ; la valeur s'y ajoute sous
/// `value` (sous `change` pour une liste).
pub(crate) struct FieldEvent<'a> {
    pub name: &'a str,
    pub context: Vec<(&'a str, Dynamic<Value>)>,
}

impl FieldEvent<'_> {
    /// L'action qui envoie le chemin `path` du modèle sous `entry`.
    fn action(&self, entry: &'static str, path: &str) -> Action {
        let mut context = self.context.clone();
        context.push((entry, Dynamic::path(path)));
        Action::event(self.name, context)
    }
}

/// A field's `key` component and its data model entries.
///
/// The value sits under `key`, plus the side entries of a rich text or a list; the field's
/// help, if any, rides on the component itself. A bound list's `invalid_text` joins its
/// items' markdown.
pub(crate) fn field_components(
    key: &str,
    f: &ParamField,
    event: &FieldEvent<'_>,
    palette: &[String],
    invalid_text: Option<&RefusedText>,
) -> (Component, serde_json::Map<String, Value>) {
    let mut data = serde_json::Map::new();
    let path = format!("/{key}");
    let mut markdown: Option<String> = None;
    let action = Some(event.action("value", &path));
    let label = Dynamic::Literal(f.label.clone());
    let help = f.help.clone().map(Dynamic::Literal);
    let kind = match f.kind {
        FieldKind::Stepper => {
            let (min, max) = stepper_bounds(f);
            ComponentKind::Stepper { label, help, value: Dynamic::path(&path), min: Some(min), max: Some(max), action }
        }
        FieldKind::Slider => ComponentKind::Slider {
            label,
            help,
            value: Dynamic::path(&path),
            min: f.min.unwrap_or(SLIDER_DEFAULT_MIN),
            max: f.max.unwrap_or(SLIDER_DEFAULT_MAX),
            step: f.step,
            action,
        },
        FieldKind::Color => {
            ComponentKind::ColorField { label, help, value: Dynamic::path(&path), palette: palette.to_vec(), action }
        }
        FieldKind::Select => {
            ComponentKind::Select { label, help, value: Dynamic::path(&path), options: f.options.clone(), action }
        }
        FieldKind::Switch => ComponentKind::Switch { label, help, value: Dynamic::path(&path), action },
        FieldKind::Text => ComponentKind::TextField { label, help, value: Dynamic::path(&path), action },
        FieldKind::Rich => {
            let source = format!("{path}-source");
            let paragraphs: Vec<Paragraph> = serde_json::from_value(f.value.clone()).unwrap_or_default();
            data.insert(format!("{key}-source"), f.value.clone());
            markdown = Some(paragraphs_to_markdown(&paragraphs));
            ComponentKind::RichTextField {
                label,
                help,
                value: Dynamic::path(&path),
                source: Dynamic::path(&source),
                palette: palette.to_vec(),
                action: Some(event.action("value", &source)),
            }
        }
        FieldKind::List => {
            let change = format!("{path}-change");
            data.insert(format!("{key}-change"), Value::Null);
            data.insert(format!("{key}-markdown"), rich_markdown(&f.value, &f.columns, invalid_text));
            ComponentKind::ListTable {
                label,
                help,
                rows: Dynamic::path(&path),
                change: Dynamic::path(&change),
                markdown: Dynamic::path(format!("{path}-markdown")),
                columns: f.columns.clone(),
                min: f.min.map_or(0, |m| oku_slides_core::num::trunc_u32(m.max(0.0))),
                max: f.max.map(|m| oku_slides_core::num::trunc_u32(m.max(0.0))),
                item_label: f.item_label.clone(),
                palette: palette.to_vec(),
                action: Some(event.action("change", &change)),
                data: None,
            }
        }
    };
    data.insert(key.to_owned(), markdown.map_or_else(|| f.value.clone(), Value::from));
    (Component::new(key, kind), data)
}

/// The editing markdown of the `rich` cells of items `rows`: `{id: {column: markdown}}`; a
/// nested list's under the key `id/column/sub-id`. A refused cell has no item value: its raw
/// text (`invalid_text`) is edited as is, never escaped.
fn rich_markdown(rows: &Value, columns: &[ListColumn], invalid_text: Option<&RefusedText>) -> Value {
    let mut out = serde_json::Map::new();
    let mut refused: BTreeMap<&str, &BTreeMap<String, String>> =
        invalid_text.into_iter().flatten().map(|(row, fields)| (row.as_str(), fields)).collect();
    let rich = columns.iter().filter(|c| c.kind == ColumnKind::Rich).map(|c| c.key.as_str());
    cells_markdown(rows, &rich.collect::<Vec<_>>(), "", &mut refused, &mut out);
    for row in rows.as_array().into_iter().flatten() {
        let Some(id) = row.get("id").and_then(Value::as_str) else { continue };
        // A nested list (one level): its items, under `id/column/`.
        for c in columns.iter().filter(|c| c.kind == ColumnKind::List) {
            if let (Some(sub), Some(nested)) = (&c.list, row.get(&c.key)) {
                let rich = sub.columns.iter().filter(|s| s.kind == ColumnKind::Rich).map(|s| s.key.as_str());
                let prefix = format!("{id}/{}/", c.key);
                cells_markdown(nested, &rich.collect::<Vec<_>>(), &prefix, &mut BTreeMap::new(), &mut out);
            }
        }
    }
    // A refused row is an item; one that is not still keeps its text.
    for (row, fields) in refused {
        out.insert(row.to_owned(), Value::Object(texts(fields)));
    }
    Value::Object(out)
}

/// The markdown of the rich columns `rich` of items `rows`, under keys prefixed by `prefix`,
/// with the raw text `refused` holds for a row (taken from it).
fn cells_markdown(
    rows: &Value,
    rich: &[&str],
    prefix: &str,
    refused: &mut BTreeMap<&str, &BTreeMap<String, String>>,
    out: &mut serde_json::Map<String, Value>,
) {
    for row in rows.as_array().into_iter().flatten() {
        let Some(id) = row.get("id").and_then(Value::as_str) else { continue };
        let mut cells: serde_json::Map<String, Value> = rich
            .iter()
            .filter_map(|&k| {
                let paragraphs: Vec<Paragraph> = serde_json::from_value(row.get(k)?.clone()).ok()?;
                Some((k.to_owned(), Value::from(paragraphs_to_markdown(&paragraphs))))
            })
            .collect();
        if let Some(fields) = refused.remove(id) {
            cells.extend(texts(fields));
        }
        if !cells.is_empty() {
            out.insert(format!("{prefix}{id}"), Value::Object(cells));
        }
    }
}

/// `fields`' raw texts as model values.
fn texts(fields: &BTreeMap<String, String>) -> serde_json::Map<String, Value> {
    fields.iter().map(|(field, text)| (field.clone(), Value::from(text.as_str()))).collect()
}

/// `show_variants` : tiroir de miniatures ; `variant {index}` au clic.
pub(crate) fn variants(id: &str, spec: &ShowVariants, svgs: &[std::sync::Arc<str>], l: &Localizer) -> Surface {
    let ids: Vec<String> = (0..svgs.len()).map(|i| format!("v{i}")).collect();
    let refs: Vec<&str> = ids.iter().map(String::as_str).collect();
    let mut components = vec![
        Component::column("root", &["title", "row", "close"]),
        Component::text("title", l.tr("agent-surface-variants"), Some(TextVariant::H4)),
        Component::row("row", &refs),
        Component::button("close", l.tr("agent-surface-close"), false, Action::named("dismiss")),
    ];
    for (i, (vid, (svg, v))) in ids.iter().zip(svgs.iter().zip(&spec.variants)).enumerate() {
        components.push(Component::new(
            vid,
            ComponentKind::SlideThumb {
                svg: svg.to_string(),
                label: Dynamic::Literal(format!("{} · {}", i + 1, v.label)),
                action: Some(Action::event("variant", [("index", lit(json!(i)))])),
            },
        ));
    }
    surface(id, Place::Drawer, None, components, json!({}))
}

#[cfg(test)]
#[path = "forms_tests.rs"]
mod forms_tests;
