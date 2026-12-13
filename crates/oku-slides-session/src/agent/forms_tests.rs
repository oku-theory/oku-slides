use oku_slides_a2ui::{ChoiceOption, ColumnKind, DataChoice, ListColumn, SubColumn, SubList};
use oku_slides_i18n::Localizer;
use rstest::rstest;
use speculoos::prelude::*;

use serde_json::{Value, json};

use super::{
    Anchor, AskChoice, AskRewrite, FieldKind, FormExtras, ListHeader, ParamField, PermissionChoice, PermissionKind,
    Place, ShowParams, ShowVariants, Surface, Variant, choice, confirm, params, params_with, permission, rewrite,
    variants,
};

#[test]
fn surface_json_round_trips() {
    let l = Localizer::new(Some("fr"));
    let s = confirm("c-1", "Sûr ?", None, None, &l);
    let back: Surface = serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
    assert_that!(back).is_equal_to(&s);
}

fn fr() -> Localizer {
    Localizer::new(Some("fr"))
}

fn options() -> Vec<ChoiceOption> {
    vec![
        ChoiceOption { id: "a".into(), label: "Deux colonnes".into(), hint: None },
        ChoiceOption { id: "b".into(), label: "Citation".into(), hint: Some("sobre".into()) },
    ]
}

#[test]
fn choice_with_anchor_goes_to_sheet() {
    let spec = AskChoice {
        question: "Quelle mise en page ?".into(),
        options: options(),
        anchor: Some(Anchor { slide: "s-4".into(), owner: "e-2".into(), field: None }),
    };
    let s = choice("ask-1", &spec, &fr());
    assert_that!(s.place).is_equal_to(Place::Sheet);
    insta::assert_json_snapshot!(s);
}

/// t-326 : l'ancre part à l'interface en `{slide, owner, field}`, sans `field` pour un élément entier.
#[test]
fn anchor_serializes_owner_and_field() {
    let element = Anchor { slide: "s-4".into(), owner: "e-2".into(), field: None };
    let field = Anchor { slide: "s-4".into(), owner: "s-4".into(), field: Some("title".into()) };
    assert_that!(serde_json::to_value(&element).unwrap()).is_equal_to(json!({ "slide": "s-4", "owner": "e-2" }));
    assert_that!(serde_json::to_value(&field).unwrap())
        .is_equal_to(json!({ "slide": "s-4", "owner": "s-4", "field": "title" }));
}

/// t-326 : l'ancienne forme `element: "@title"` est refusée, sans compatibilité.
#[test]
fn anchor_in_the_old_at_param_shape_is_refused() {
    let old = serde_json::from_value::<Anchor>(json!({ "slide": "s-4", "element": "@title" }));
    assert_that!(old.is_err()).is_true();
    let rewrite =
        serde_json::from_value::<AskRewrite>(json!({ "slide": "s-4", "element": "@title", "proposals": ["a", "b"] }));
    assert_that!(rewrite.is_err()).is_true();
}

#[test]
fn choice_without_anchor_goes_to_thread() {
    let spec = AskChoice { question: "Laquelle ?".into(), options: options(), anchor: None };
    assert_that!(choice("ask-2", &spec, &fr()).place).is_equal_to(Place::Thread);
}

#[test]
fn params_surface_is_live_in_the_thread() {
    let s = every_form().into_iter().find(|s| s.id == "show-5").unwrap();
    assert_that!(s.place).is_equal_to(Place::Thread);
    assert_that!(s.live).is_true();
}

fn rich_spec() -> ShowParams {
    serde_json::from_value(json!({ "title": "T", "slide": "s-1", "fields": [{
        "label": "Corps", "kind": "rich", "value": [{ "runs": [{ "t": "Un", "bold": true }] }],
        "op_template": { "op": "set_param", "target": { "slide": "s-1" }, "param": "body", "value": "$value" }
    }] }))
    .unwrap()
}

#[test]
fn params_with_a_rich_field_shows_its_markdown() {
    let s = params("show-1", &rich_spec(), &[], &fr());
    assert_that!(serde_json::to_string(&s.messages).unwrap().as_str()).contains("**Un**");
}

#[test]
fn params_with_a_rich_field_sends_its_source_paragraphs() {
    let s = params("show-1", &rich_spec(), &[], &fr());
    assert_that!(serde_json::to_string(&s.messages).unwrap().as_str()).contains("\"path\":\"/f0-source\"");
}

fn stepper_spec(bounds: &Value) -> ShowParams {
    let mut field = json!({ "label": "Colonnes", "kind": "stepper", "value": 4, "op_template": null });
    field.as_object_mut().unwrap().extend(bounds.as_object().unwrap().clone());
    serde_json::from_value(json!({ "title": "T", "slide": "", "fields": [field] })).unwrap()
}

/// The `Stepper` component `params` sends, as JSON.
fn sent_stepper(bounds: &Value) -> Value {
    let s = params("show-1", &stepper_spec(bounds), &[], &fr());
    let messages = serde_json::to_value(&s.messages).unwrap();
    let components = messages.as_array().unwrap().iter().filter_map(|m| m["updateComponents"]["components"].as_array());
    components.flatten().find(|c| c["component"] == "Stepper").unwrap().clone()
}

#[rstest::rstest]
#[case::no_bound(json!({}), 1, 24)]
#[case::min_only(json!({ "min": 2.6 }), 3, 24)]
#[case::max_only(json!({ "max": 6 }), 1, 6)]
fn params_stepper_sends_explicit_rounded_bounds(#[case] bounds: Value, #[case] min: i64, #[case] max: i64) {
    let c = sent_stepper(&bounds);
    assert_that!((c["min"].as_i64(), c["max"].as_i64())).is_equal_to((Some(min), Some(max)));
}

#[test]
fn stepper_defaults_equal_those_of_the_ui_catalog() {
    let catalog = include_str!("../../../../ui/src/a2ui/catalog.tsx");
    let expected = [
        format!("export const STEPPER_DEFAULT_MIN = {};", super::STEPPER_DEFAULT_MIN),
        format!("export const STEPPER_DEFAULT_MAX = {};", super::STEPPER_DEFAULT_MAX),
    ];
    for line in expected {
        assert_that!(catalog).contains(line.as_str());
    }
}

fn host_spec() -> ShowParams {
    serde_json::from_value(json!({ "title": "T", "slide": "", "fields": [
        { "label": "Titre", "kind": "text", "value": "x", "op_template": null }
    ] }))
    .unwrap()
}

#[test]
fn params_with_keys_puts_the_key_in_the_action() {
    let extras = FormExtras { lists: &[], keys: &["title".into()], notes: &[], closable: false };
    let json = serde_json::to_string(&params_with("host-widget", &host_spec(), &extras, &[], &fr()).messages).unwrap();
    assert_that!(json.as_str()).contains("\"key\"");
}

#[test]
fn params_with_notes_shows_them() {
    let extras = FormExtras { lists: &[], keys: &[], notes: &["n1".into()], closable: false };
    let json = serde_json::to_string(&params_with("host-widget", &host_spec(), &extras, &[], &fr()).messages).unwrap();
    assert_that!(json.as_str()).contains("n1");
}

/// The `f0` component and the body's children of a form with one field of `kind`, with `help`.
fn help_form(kind: &str, value: &Value, help: Option<&str>) -> (Value, Value) {
    let spec: ShowParams = serde_json::from_value(json!({ "title": "T", "slide": "", "fields": [
        { "label": "Surtitre", "kind": kind, "value": value, "op_template": null, "help": help }
    ] }))
    .unwrap();
    let extras = FormExtras { lists: &[], keys: &[], notes: &[], closable: false };
    let json = serde_json::to_value(params_with("host-widget", &spec, &extras, &[], &fr())).unwrap();
    let components = json["messages"][1]["updateComponents"]["components"].as_array().unwrap().clone();
    let field = components.iter().find(|c| c["id"] == "f0").unwrap().clone();
    let body = components.iter().find(|c| c["id"] == "body").unwrap()["children"].clone();
    (field, body)
}

#[rstest]
#[case::text("text", json!("x"))]
#[case::rich("rich", json!([{ "runs": [{ "t": "x" }] }]))]
#[case::stepper("stepper", json!(2))]
#[case::slider("slider", json!(0.5))]
#[case::color("color", json!("#112233"))]
#[case::select("select", json!("a"))]
#[case::switch("switch", json!(true))]
#[case::list("list", json!([]))]
fn params_with_field_help_rides_on_the_field_component(#[case] kind: &str, #[case] value: Value) {
    let (field, body) = help_form(kind, &value, Some("Au-dessus du titre"));
    assert_that!(field["help"].clone()).is_equal_to(json!("Au-dessus du titre"));
    assert_that!(body).is_equal_to(json!(["title", "f0"]));
}

#[test]
fn params_with_field_without_help_has_no_help() {
    let (field, body) = help_form("text", &json!("x"), None);
    assert_that!(field.get("help")).is_none();
    assert_that!(body).is_equal_to(json!(["title", "f0"]));
}

#[test]
fn params_with_not_closable_has_no_close_button() {
    let extras = FormExtras { lists: &[], keys: &[], notes: &[], closable: false };
    let json = serde_json::to_string(&params_with("host-widget", &host_spec(), &extras, &[], &fr()).messages).unwrap();
    assert_that!(json.contains("dismiss")).is_false();
}

fn list_spec() -> ShowParams {
    serde_json::from_value(json!({ "title": "T", "slide": "", "fields": [{
        "label": "Étapes", "kind": "list", "value": [{ "id": "d0", "date": "2019" }], "op_template": null,
        "columns": [{ "key": "date", "label": "Date", "kind": "text" }], "item_label": "étape", "min": 1.0, "max": 8.0
    }] }))
    .unwrap()
}

#[test]
fn params_with_a_list_field_shows_a_list_table_whose_action_carries_the_change() {
    let extras = FormExtras { lists: &[], keys: &["etapes".into()], notes: &[], closable: false };
    let s = params_with("host-widget", &list_spec(), &extras, &[], &fr());
    let messages = serde_json::to_value(&s.messages).unwrap();
    let components = messages[1]["updateComponents"]["components"].as_array().cloned().unwrap_or_default();
    let table = components.into_iter().find(|c| c["id"] == "f0").unwrap();
    assert_that!(table["component"].clone()).is_equal_to(json!("ListTable"));
    assert_that!(table["rows"].clone()).is_equal_to(json!({ "path": "/f0" }));
    assert_that!(table["change"].clone()).is_equal_to(json!({ "path": "/f0-change" }));
    assert_that!((table["min"].clone(), table["max"].clone(), table["item_label"].clone())).is_equal_to((
        json!(1),
        json!(8),
        json!("étape"),
    ));
    assert_that!(table["columns"][0]["kind"].clone()).is_equal_to(json!("text"));
    assert_that!(table["action"]["event"]["context"].clone()).is_equal_to(json!({
        "field": 0, "change": { "path": "/f0-change" }, "key": "etapes"
    }));
    let data = &messages[2]["updateDataModel"]["value"];
    assert_that!((data["f0"].clone(), data["f0-change"].clone()))
        .is_equal_to((json!([{ "id": "d0", "date": "2019" }]), Value::Null));
}

#[test]
fn params_with_a_list_field_gives_the_markdown_of_its_rich_cells() {
    let spec: ShowParams = serde_json::from_value(json!({ "title": "T", "slide": "", "fields": [{
        "label": "Étapes", "kind": "list", "op_template": null,
        "value": [{ "id": "d0", "date": "2019", "texte": [{ "runs": [{ "t": "Un", "bold": true }] }] }],
        "columns": [{ "key": "date", "label": "Date", "kind": "text" }, { "key": "texte", "label": "Texte", "kind": "rich" }]
    }] }))
    .unwrap();
    let s = params("show-1", &spec, &[], &fr());
    let messages = serde_json::to_value(&s.messages).unwrap();
    assert_that!(messages[2]["updateDataModel"]["value"]["f0-markdown"].clone())
        .is_equal_to(json!({ "d0": { "texte": "**Un**" } }));
}

#[test]
fn frozen_choice_with_answer_shows_it() {
    let s = super::frozen_choice("ask-2", "Laquelle ?", Some("Bleu nuit"), &fr());
    assert_that!(s.live).is_false();
    insta::assert_json_snapshot!(s);
}

#[test]
fn frozen_choice_without_answer_says_cancelled() {
    let s = super::frozen_choice("ask-2", "Laquelle ?", None, &fr());
    assert_that!(serde_json::to_string(&s).unwrap()).contains("Question annulée");
}

/// The yes button of a danger confirmation shows the verb the user must say.
#[rstest]
#[case::en("en", "Merge")]
#[case::fr("fr", "Fusionner")]
fn confirm_danger_button_label_is_verb(#[case] locale: &str, #[case] want: &str) {
    let l = Localizer::new(Some(locale));
    let s = confirm("ask-3", "Fusionner ?", Some(l.tr("agent-surface-verb-merge")), None, &l);
    assert_that!(buttons(&s).first()).is_equal_to(Some(&btn(want.into(), true, true, None)));
}

/// The heard line shows under the buttons, as plain text.
#[test]
fn confirm_with_line_shows_it_under_the_buttons() {
    let s = confirm("ask-3", "Fusionner ?", None, Some("Entendu : « oui »"), &fr());
    let json = serde_json::to_string(&s).unwrap();
    assert_that!(json).contains("Entendu : « oui »");
    assert_that!(json).contains(r#""children":["message","buttons","heard"]"#);
}

#[test]
fn confirm_is_a_modal_with_two_buttons() {
    let s = confirm("ask-3", "Remplacer le fichier ?", Some(fr().tr("agent-surface-confirm-danger")), None, &fr());
    assert_that!(s.place).is_equal_to(Place::Modal);
    insta::assert_json_snapshot!(s);
}

fn choices(kinds: &[(&str, PermissionKind)]) -> Vec<PermissionChoice> {
    kinds.iter().map(|(name, kind)| PermissionChoice { name: (*name).into(), kind: *kind }).collect()
}

/// Un bouton d'une surface, tel que l'interface le reçoit.
#[derive(Debug, PartialEq)]
struct Btn {
    label: String,
    primary: bool,
    danger: bool,
    /// `index` de l'action d'une permission.
    index: Option<u64>,
}

const fn btn(label: String, primary: bool, danger: bool, index: Option<u64>) -> Btn {
    Btn { label, primary, danger, index }
}

/// Les boutons d'une surface, dans l'ordre d'affichage (enfants de `buttons`, sinon ordre des composants).
fn buttons(s: &super::Surface) -> Vec<Btn> {
    let json = serde_json::to_value(s).expect("surface en JSON");
    let components = json["messages"]
        .as_array()
        .and_then(|m| m.iter().find_map(|m| m.get("updateComponents")))
        .and_then(|u| u["components"].as_array())
        .expect("updateComponents")
        .clone();
    let by_id = |id: &str| components.iter().find(|c| c["id"] == id).cloned();
    let row: Vec<serde_json::Value> =
        components.iter().find(|c| c["id"] == "buttons").and_then(|r| r["children"].as_array()).map_or_else(
            || components.iter().filter(|c| c["component"] == "Button").cloned().collect(),
            |ids| ids.iter().filter_map(|id| id.as_str().and_then(by_id)).collect(),
        );
    row.iter()
        .map(|c| Btn {
            label: c["label"].as_str().unwrap_or_default().to_owned(),
            primary: c["primary"] == true,
            danger: c["danger"] == true,
            index: c["action"]["event"]["context"]["index"].as_u64(),
        })
        .collect()
}

fn title_of(s: &super::Surface) -> String {
    let json = serde_json::to_value(s).expect("surface en JSON");
    json["messages"][1]["updateComponents"]["components"]
        .as_array()
        .and_then(|cs| cs.iter().find(|c| c["id"] == "title"))
        .and_then(|c| c["text"].as_str())
        .unwrap_or_default()
        .to_owned()
}

#[test]
fn permission_orders_buttons_from_safest_and_keeps_the_agent_index() {
    let s = permission(
        "perm-1",
        "Écrire ?",
        &choices(&[
            ("Toujours autoriser", PermissionKind::AllowAlways),
            ("Toujours refuser", PermissionKind::RejectAlways),
            ("Autoriser une fois", PermissionKind::AllowOnce),
            ("Refuser", PermissionKind::RejectOnce),
        ]),
        None,
        None,
        &fr(),
    );
    assert_that!(buttons(&s)).is_equal_to(vec![
        btn("Autoriser une fois".into(), true, false, Some(2)),
        btn("Refuser".into(), false, false, Some(3)),
        btn("Toujours refuser".into(), false, false, Some(1)),
        btn("Toujours autoriser · pour toujours".into(), false, true, Some(0)),
    ]);
}

/// Each button's action carries the option's index and kind, even with two options of one kind.
#[test]
fn permission_buttons_carry_their_kind() {
    let s = permission(
        "perm-1",
        "Écrire ?",
        &choices(&[
            ("Une fois", PermissionKind::AllowOnce),
            ("Encore une fois", PermissionKind::AllowOnce),
            ("Toujours", PermissionKind::AllowAlways),
            ("Non", PermissionKind::RejectOnce),
            ("Jamais", PermissionKind::RejectAlways),
            ("Autre", PermissionKind::Other),
        ]),
        None,
        None,
        &fr(),
    );
    let json = serde_json::to_value(&s).expect("surface en JSON");
    let components = json["messages"][1]["updateComponents"]["components"].as_array().expect("components").clone();
    let mut got: Vec<(u64, String)> = components
        .iter()
        .filter(|c| c["component"] == "Button")
        .map(|c| {
            let context = &c["action"]["event"]["context"];
            (context["index"].as_u64().expect("index"), context["kind"].as_str().expect("kind").to_owned())
        })
        .collect();
    got.sort();
    let expected = ["allow_once", "allow_once", "allow_always", "reject_once", "reject_always", "other"];
    let expected: Vec<(u64, String)> = (0..).zip(expected.map(str::to_owned)).collect();
    assert_that!(got).is_equal_to(expected);
}

#[test]
fn permission_without_allow_once_has_no_primary() {
    let s = permission(
        "perm-1",
        "Écrire ?",
        &choices(&[("Toujours autoriser", PermissionKind::AllowAlways), ("Refuser", PermissionKind::RejectOnce)]),
        None,
        None,
        &fr(),
    );
    assert_that!(buttons(&s)).is_equal_to(vec![
        btn("Refuser".into(), false, false, Some(1)),
        btn("Toujours autoriser · pour toujours".into(), false, true, Some(0)),
    ]);
}

#[test]
fn permission_misleading_label_still_gets_the_always_tag() {
    // Un agent qui présente « toujours » comme « une fois » : la mention de l'app le trahit.
    let s = permission(
        "perm-1",
        "Écrire ?",
        &choices(&[("Autoriser une fois", PermissionKind::AllowAlways)]),
        None,
        None,
        &fr(),
    );
    assert_that!(buttons(&s)).is_equal_to(vec![btn("Autoriser une fois · pour toujours".into(), false, true, Some(0))]);
}

#[test]
fn permission_unknown_kind_is_engaging_and_never_primary() {
    let s =
        permission("perm-1", "Écrire ?", &choices(&[("Pour la session", PermissionKind::Other)]), None, None, &fr());
    assert_that!(buttons(&s)).is_equal_to(vec![btn("Pour la session".into(), false, true, Some(0))]);
}

#[test]
fn permission_primary_is_the_first_of_several_allow_once() {
    let s = permission(
        "perm-1",
        "Écrire ?",
        &choices(&[("Ce fichier", PermissionKind::AllowOnce), ("Ce dossier", PermissionKind::AllowOnce)]),
        None,
        None,
        &fr(),
    );
    assert_that!(buttons(&s).iter().map(|b| b.primary).collect::<Vec<_>>()).is_equal_to(vec![true, false]);
}

#[test]
fn permission_without_title_says_what_it_asks() {
    let s = permission("perm-1", " ", &choices(&[("Refuser", PermissionKind::RejectOnce)]), None, None, &fr());
    assert_that!(title_of(&s)).is_equal_to("L'agent demande une permission".to_owned());
}

#[test]
fn danger_confirm_marks_its_yes_button_danger() {
    let s = confirm("ask-3", "Remplacer ?", Some(fr().tr("agent-surface-confirm-danger")), None, &fr());
    assert_that!(buttons(&s).iter().map(|b| (b.primary, b.danger)).collect::<Vec<_>>())
        .is_equal_to(vec![(true, true), (false, false)]);
}

#[test]
fn calm_confirm_has_no_danger_button() {
    let s = confirm("ask-4", "Continuer ?", None, None, &fr());
    assert_that!(buttons(&s).iter().any(|b| b.danger)).is_false();
}

/// Une surface de chaque forme, telle que l'interface la reçoit.
#[expect(clippy::too_many_lines, reason = "fixture table: one literal surface per form")]
fn every_form() -> Vec<super::Surface> {
    let l = fr();
    let anchor = Some(Anchor { slide: "s-4".into(), owner: "e-2".into(), field: None });
    let field = |label: &str, kind, value| ParamField {
        label: label.into(),
        kind,
        value,
        op_template: json!({ "op": "set_style", "slide": "s-4", "value": "$value" }),
        min: None,
        max: None,
        step: None,
        options: vec![],
        columns: Vec::new(),
        item_label: None,
        help: None,
    };
    let show = ShowParams {
        title: "Réglages".into(),
        slide: "s-4".into(),
        fields: vec![
            ParamField { min: Some(1.0), max: Some(6.0), ..field("Colonnes", FieldKind::Stepper, json!(2)) },
            ParamField {
                min: Some(0.0),
                max: Some(64.0),
                step: Some(4.0),
                ..field("Espacement", FieldKind::Slider, json!(16))
            },
            field("Accent", FieldKind::Color, json!("#c2573a")),
            ParamField { options: options(), ..field("Mise en page", FieldKind::Select, json!("a")) },
            ParamField {
                help: Some("Sous le graphique".into()),
                ..field("Légende", FieldKind::Text, json!("Source : Insee"))
            },
            field("Corps", FieldKind::Rich, json!([{ "runs": [{ "t": "Un", "bold": true }] }])),
        ],
    };
    let variants_spec = ShowVariants {
        slide: "s-4".into(),
        variants: vec![Variant { label: "Aérée".into(), ops: vec![] }, Variant { label: "Dense".into(), ops: vec![] }],
    };
    let svgs =
        ["<svg xmlns=\"http://www.w3.org/2000/svg\"/>".into(), "<svg xmlns=\"http://www.w3.org/2000/svg\"/>".into()];
    let turn = crate::agent::turn_view::TurnView {
        n: 3,
        prompt: "Change le fond de la slide quatre.".into(),
        plan: Vec::new(),
        steps: vec![
            oku_slides_a2ui::TimelineStep {
                detail: Some("Le titre passe en blanc.".into()),
                ..oku_slides_a2ui::TimelineStep::new("Bleu nuit choisi.", oku_slides_a2ui::StepStatus::Completed)
            },
            oku_slides_a2ui::TimelineStep {
                count: Some(6),
                calls: vec![oku_slides_a2ui::ToolCallDetail {
                    label: "apply".into(),
                    status: oku_slides_a2ui::StepStatus::Completed,
                    input: Some("{\n  \"slide\": 4\n}".into()),
                    output: Some("fond posé".into()),
                }],
                ..oku_slides_a2ui::TimelineStep::new("apply", oku_slides_a2ui::StepStatus::Completed)
            },
        ],
        tools: 6,
        notes: 1,
        narration: String::new(),
        images: Vec::new(),
        documents: Vec::new(),
        state: crate::agent::turn_view::TurnState::Done { secs: 38 },
    };
    // Une question du fil en attente (vivante, au dock) et une question répondue (figée, dans son tour).
    let mut ask8 =
        choice("ask-8", &AskChoice { question: "Quelle couleur ?".into(), options: options(), anchor: None }, &l);
    ask8.turn = Some(3);
    let mut ask7 = super::frozen_choice("ask-7", "Quelle mise en page ?", Some("Deux colonnes"), &l);
    ask7.turn = Some(3);
    let report = crate::agent::receipt::Report {
        title: "Slide 4 : fond bleu nuit".into(),
        facts: vec!["titre en blanc".into(), "surtitre bleu clair".into()],
        slide: Some("s-4".into()),
        swatch: Some("#00154e".into()),
        why: Some("Le modèle `content` n'a pas de fond : rectangle pleine page ajouté.".into()),
        actions: vec![crate::agent::receipt::NextStep {
            label: "Autre couleur".into(),
            prompt: Some("Essaie un vert sapin".into()),
        }],
    };
    let mut report8 = crate::agent::receipt::receipt(
        "report-8",
        &report,
        Some(&oku_slides_a2ui::SlideRef { id: "s-4".into(), hash: "0123456789abcdef0123456789abcdef".into() }),
        &[],
        &l,
    );
    report8.turn = Some(3);
    // A receipt's traces: two elements still there (one with changed data), one removed since.
    let trace = |element: &str, name: &str| crate::agent::ElementTrace {
        slide: "s-4".into(),
        element: element.into(),
        name: crate::agent::TraceName::Text(name.into()),
        changes: 2,
        removed: false,
        data: false,
    };
    let traces = [
        trace("e-2", "Ventes du trimestre"),
        crate::agent::ElementTrace { data: true, ..trace("e-3", "Chiffre d'affaires") },
        crate::agent::ElementTrace { removed: true, ..trace("e-4", "Ancienne note") },
    ]
    .map(crate::agent::Trace::Element);
    let spec10 = crate::agent::receipt::Report { actions: Vec::new(), why: None, ..report.clone() };
    let mut report10 = crate::agent::receipt::receipt("report-10", &spec10, None, &traces, &l);
    report10.turn = Some(3);
    let render_spec = crate::agent::Render {
        components: serde_json::from_value(json!([
            {"id": "root", "component": "Card", "child": "col", "tone": "accent"},
            {"id": "col", "component": "Column", "children": ["t", "b", "go"]},
            {"id": "t", "component": "Text", "text": "Trois palettes possibles", "variant": "h4"},
            {"id": "b", "component": "Badge", "text": "nouveau", "tone": "accent"},
            {"id": "go", "component": "Button", "label": "Essaie la deuxième", "action": {"event": {"name": "suggest", "context": {"prompt": "Essaie la deuxième"}}}}
        ]))
        .unwrap(),
    };
    let mut render9 = crate::agent::render::render("render-9", &render_spec).unwrap();
    render9.turn = Some(3);
    // Réglages de l'hôte : champs adressés par clé, une note, sans « × ».
    let host = ShowParams {
        title: "Paramètres de citation".into(),
        slide: String::new(),
        fields: vec![
            ParamField { op_template: serde_json::Value::Null, ..field("Source", FieldKind::Text, json!("Insee")) },
            ParamField {
                op_template: serde_json::Value::Null,
                ..field("Corps", FieldKind::Rich, json!([{ "runs": [{ "t": "Un" }] }]))
            },
            ParamField {
                op_template: serde_json::Value::Null,
                min: Some(0.0),
                max: Some(8.0),
                item_label: Some("étape".into()),
                columns: vec![
                    ListColumn {
                        key: "date".into(),
                        label: "Date".into(),
                        kind: ColumnKind::Text,
                        options: vec![],
                        list: None,
                    },
                    ListColumn {
                        key: "texte".into(),
                        label: "Texte".into(),
                        kind: ColumnKind::Rich,
                        options: vec![],
                        list: None,
                    },
                    ListColumn {
                        key: "ton".into(),
                        label: "Ton".into(),
                        kind: ColumnKind::Select,
                        options: options(),
                        list: None,
                    },
                    ListColumn {
                        key: "taches".into(),
                        label: "Tâches".into(),
                        kind: ColumnKind::List,
                        options: vec![],
                        list: Some(Box::new(
                            SubList::new(
                                vec![
                                    SubColumn {
                                        key: "fait".into(),
                                        label: "Fait".into(),
                                        kind: ColumnKind::Flag,
                                        options: vec![],
                                    },
                                    SubColumn {
                                        key: "note".into(),
                                        label: "Note".into(),
                                        kind: ColumnKind::Rich,
                                        options: vec![],
                                    },
                                ],
                                0,
                                Some(8),
                                Some("tâche".into()),
                            )
                            .unwrap(),
                        )),
                    },
                ],
                ..field(
                    "Étapes",
                    FieldKind::List,
                    json!([{ "id": "d0", "date": "2019", "texte": [{ "runs": [{ "t": "Création" }] }], "ton": "a",
                        "taches": [{ "id": "t1", "fait": true, "note": [{ "runs": [{ "t": "Revue" }] }] }] }]),
                )
            },
        ],
    };
    let host_keys = ["source".to_owned(), "body".to_owned(), "etapes".to_owned()];
    let host_notes = ["logo : non réglable dans l'aperçu".to_owned()];
    let host_extras = FormExtras { lists: &[], keys: &host_keys, notes: &host_notes, closable: false };
    // Settings of a deck element: keyed fields, a list under its data header with refused cells,
    // no note, no close button.
    let element = ShowParams {
        title: "Paramètres de Forme".into(),
        slide: "s-4".into(),
        fields: vec![
            ParamField {
                op_template: serde_json::Value::Null,
                options: options(),
                ..field("Forme", FieldKind::Select, json!("a"))
            },
            ParamField {
                op_template: serde_json::Value::Null,
                columns: vec![
                    ListColumn {
                        key: "date".into(),
                        label: "Date".into(),
                        kind: ColumnKind::Text,
                        options: vec![],
                        list: None,
                    },
                    ListColumn {
                        key: "texte".into(),
                        label: "Texte".into(),
                        kind: ColumnKind::Rich,
                        options: vec![],
                        list: None,
                    },
                ],
                ..field("Étapes", FieldKind::List, json!([{ "id": "r1", "date": "2019" }]))
            },
        ],
    };
    let element_keys = ["shape".to_owned(), "etapes".to_owned()];
    let element_lists = [ListHeader {
        key: "etapes".into(),
        name: "steps".into(),
        views: vec!["fr sur la slide 4".into(), "fr2 sur la slide 5".into()],
        view_count: 2,
        choices: vec![DataChoice { id: "d7".into(), name: "steps".into(), label: None }],
        read_only: false,
        // Two refused cells, one listed; the rich one brings its raw text.
        invalid: vec![oku_slides_a2ui::CellRef { row: "r1".into(), column: "texte".into() }],
        invalid_count: 2,
        invalid_text: std::collections::BTreeMap::from([(
            "r1".to_owned(),
            std::collections::BTreeMap::from([("texte".to_owned(), "**non fermé".to_owned())]),
        )]),
    }];
    let element_extras = FormExtras { lists: &element_lists, keys: &element_keys, notes: &[], closable: false };
    vec![
        choice("ask-1", &AskChoice { question: "Quelle mise en page ?".into(), options: options(), anchor }, &l),
        confirm(
            "ask-2",
            "Remplacer le fichier ?",
            Some(l.tr("agent-surface-verb-replace")),
            Some(&l.tr_with("agent-surface-heard", &[("text", "oui".into())])),
            &l,
        ),
        permission(
            "perm-3",
            "Écrire le fichier ?",
            &choices(&[
                ("Toujours autoriser", PermissionKind::AllowAlways),
                ("Autoriser une fois", PermissionKind::AllowOnce),
                ("Refuser", PermissionKind::RejectOnce),
            ]),
            None,
            None,
            &l,
        ),
        rewrite(
            "ask-4",
            &AskRewrite {
                slide: "s-4".into(),
                owner: "s-4".into(),
                field: Some("title".into()),
                proposals: vec!["Nos paris pour 2027".into(), "Ce que nous visons".into()],
            },
            "Nos objectifs pour 2027",
            &l,
        ),
        params("show-5", &show, &["#c2573a".into(), "#1f4e79".into()], &l),
        variants("show-6", &variants_spec, &svgs, &l),
        crate::agent::turn_view::turn_surface(&turn, &l),
        ask7,
        ask8,
        report8,
        report10,
        render9,
        params_with("host-widget", &host, &host_extras, &[], &l),
        params_with("host-element", &element, &element_extras, &[], &l),
        crate::theme_picker(
            &[
                crate::ThemeCard {
                    namespace: crate::test_support::ns("papier"),
                    name: "Papier".into(),
                    slide: "s-4".into(),
                    swatches: vec!["#ffffff".into(), "#2f5fb3".into()],
                    svg: Some("<svg xmlns=\"http://www.w3.org/2000/svg\"/>".into()),
                },
                crate::ThemeCard {
                    namespace: crate::test_support::ns("pro"),
                    name: "Pro".into(),
                    slide: "s-4".into(),
                    swatches: vec!["#101418".into()],
                    svg: None,
                },
            ],
            &crate::test_support::ns("papier"),
            &l,
        ),
        crate::deck_packs_panel(&packs_view(), &l),
        super::data_surface(
            "host-data",
            "Graphique".into(),
            {
                let chart = json!({ "data": "d-ventes",
                    "series": [{ "type": "bar" }, { "type": "bar", "stack": "total", "itemStyle": { "color": "#1F4E79" } }] });
                let dataset =
                    covering_dataset(&json!([["Mois", "Ventes", "Objectif"], ["Jan", 3, 4]]), &["mois", "ventes", "objectif"]);
                let palette = ["#1f4e79".to_owned(), "#c2573a".to_owned()];
                let colors = crate::waterfall_edit::PaneColors::new(
                    &chart,
                    &dataset,
                    &palette,
                    &crate::waterfall_edit::swatch_names(&l),
                    false,
                );
                crate::data_panel::chart_grid(
                    &chart,
                    &dataset,
                    colors,
                    oku_slides_a2ui::DataRef { id: "d-ventes".into(), name: "ventes".into(), label: Some("Ventes".into()), users: 2 },
                    vec![
                        oku_slides_a2ui::DataChoice { id: "d-ventes".into(), name: "ventes".into(), label: Some("Ventes".into()) },
                        oku_slides_a2ui::DataChoice { id: "d-budget".into(), name: "budget".into(), label: None },
                    ],
                    None,
                )
            },
        ),
        super::data_surface(
            "host-data",
            "Tableau".into(),
            crate::data_panel::table_grid(
                &json!({ "data": "d-table", "striped": true, "align": ["auto", "end"] }),
                &covering_dataset(&json!([["A", "B"], [1, null]]), &["a", "b"]),
                oku_slides_a2ui::DataRef { id: "d-table".into(), name: "table".into(), label: None, users: 1 },
                vec![oku_slides_a2ui::DataChoice { id: "d-table".into(), name: "table".into(), label: None }],
                None,
            ),
        ),
    ]
    .into_iter()
    .chain(crate::voice_panel::voice_panel_tests::covering_views().iter().map(|v| crate::VoicePanel::build(v, &l).surface()))
    .collect()
}

/// A dataset of `source` with column ids `columns` and rows `r1`, `r2`, ...
fn covering_dataset(source: &serde_json::Value, columns: &[&str]) -> oku_slides_data::Dataset {
    let mut dataset: oku_slides_data::Dataset = serde_json::from_value(json!({ "source": source })).unwrap();
    dataset.ids = std::iter::once(String::new()).chain((1..dataset.source.len()).map(|i| format!("r{i}"))).collect();
    dataset.columns = columns.iter().map(|c| (*c).to_owned()).collect();
    dataset
}

/// La vue du panneau des packs de `fixtures/roadmap.json`, aux versions figées : chaque
/// composant y paraît (refus, relation et ses boutons, ajout, mise à jour du thème).
fn packs_view() -> crate::DeckPacksView {
    let mut view = crate::test_support::session().deck_packs().unwrap();
    for (i, pack) in view.layouts.iter_mut().chain(view.widgets.iter_mut()).enumerate() {
        pack.version = format!("{i:x}").repeat(64);
    }
    view.widgets.push(crate::deck_packs::PinnedPackView {
        kind: oku_slides_core::PackKind::Widgets,
        namespace: crate::test_support::ns("acme"),
        name: "Acme".into(),
        version: "f".repeat(64),
        drift: Some(crate::Drift::Newer),
        builtin: false,
        builtin_newer: false,
        deck_only: false,
        library_has_pinned: true,
        remove_refusal: None,
        id: uuid::Uuid::from_u128(0xac3e),
        guide: None,
        installable: None,
        openable: true,
    });
    view.addable.insert(oku_slides_core::PackKind::Widgets, vec![(crate::test_support::ns("hifi"), "Hi-fi".into())]);
    view.theme.outdated = true;
    view
}

/// Contrat avec l'interface : `ui/src/a2ui/fixtures/agent-surfaces.json`, que
/// `catalog.schemas.render.test.tsx` fait valider par le catalogue TypeScript.
/// `OKU_UPDATE_FIXTURES=1` le réécrit.
#[test]
fn every_form_matches_the_ui_fixture() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../ui/src/a2ui/fixtures/agent-surfaces.json");
    let json = serde_json::to_string_pretty(&every_form()).unwrap() + "\n";
    if std::env::var_os("OKU_UPDATE_FIXTURES").is_some() {
        std::fs::create_dir_all(std::path::Path::new(path).parent().unwrap()).unwrap();
        std::fs::write(path, &json).unwrap();
    }
    let fixture = std::fs::read_to_string(path).unwrap_or_default();
    assert_that!(fixture).named("OKU_UPDATE_FIXTURES=1 pour régénérer").is_equal_to(json);
}

#[test]
fn set_value_updates_the_data_model_sent_on_resync() {
    let mut s = every_form().into_iter().find(|s| s.id == "show-5").unwrap();
    s.set_value("f2", &json!("#1f4e79"));
    let json = serde_json::to_value(&s).unwrap();
    let model = json["messages"].as_array().unwrap().iter().find_map(|m| m.get("updateDataModel")).unwrap();
    assert_that!(model["value"]["f2"].clone()).is_equal_to(json!("#1f4e79"));
    assert_that!(model["value"]["f1"].clone()).is_equal_to(json!(16));
}

/// `question` (et non le préfixe `ask-` de l'identifiant) désigne ce qui attend une réponse.
#[test]
fn question_marks_exactly_the_surfaces_awaiting_an_answer() {
    let questions: Vec<String> = every_form().into_iter().filter(|s| s.question).map(|s| s.id).collect();
    // `ask-7` est la version figée d'une question répondue : ce n'en est plus une.
    assert_that!(questions).is_equal_to(vec![
        "ask-1".to_owned(),
        "ask-2".to_owned(),
        "perm-3".to_owned(),
        "ask-4".to_owned(),
        "ask-8".to_owned(),
    ]);
}

/// The `text` of every text component of a surface.
fn texts(s: &super::Surface) -> Vec<String> {
    let json = serde_json::to_value(s).expect("surface en JSON");
    json["messages"][1]["updateComponents"]["components"]
        .as_array()
        .map(|cs| cs.iter().filter_map(|c| c["text"].as_str().map(str::to_owned)).collect())
        .unwrap_or_default()
}

#[test]
fn permission_with_note_shows_it_under_the_title() {
    let note = "This turn includes the received guide of X.";
    let s = permission("p", "Run tool", &choices(&[("Allow", PermissionKind::AllowOnce)]), Some(note), None, &fr());
    assert_that!(texts(&s)).contains(note.to_owned());
    let json = serde_json::to_value(&s).expect("surface en JSON");
    let components = json["messages"][1]["updateComponents"]["components"].as_array().expect("components").clone();
    let body = components.iter().find(|c| c["id"] == "body").expect("body");
    assert_that!(body["children"].clone()).is_equal_to(json!(["title", "note", "buttons"]));
}

#[test]
fn permission_without_note_has_no_note_component() {
    let s = permission("p", "Run tool", &choices(&[("Allow", PermissionKind::AllowOnce)]), None, None, &fr());
    let json = serde_json::to_value(&s).expect("surface en JSON");
    let components = json["messages"][1]["updateComponents"]["components"].as_array().expect("components").clone();
    assert_that!(components.iter().any(|c| c["id"] == "note")).is_false();
}

/// A variant's ops still parse as `apply`'s ops, its schema only naming them (t-1976).
#[test]
fn show_variants_with_an_unknown_op_is_refused() {
    let spec = json!({ "slide": "s", "variants": [{ "label": "A", "ops": [{ "op": "no_such_op" }] }] });
    assert_that!(serde_json::from_value::<ShowVariants>(spec)).is_err();
}

/// A variant's op in `apply`'s shape parses into that op.
#[test]
fn show_variants_with_an_apply_op_parses_it() {
    let spec = json!({ "slide": "s", "variants": [{ "label": "A", "ops": [{ "op": "set_theme", "theme": "pro" }] }] });
    let parsed: ShowVariants = serde_json::from_value(spec).unwrap();
    assert_that!(parsed.variants[0].ops.len()).is_equal_to(1);
}
