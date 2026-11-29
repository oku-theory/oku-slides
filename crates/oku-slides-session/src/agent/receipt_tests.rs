use oku_slides_a2ui::SlideRef;
use oku_slides_i18n::Localizer;
use speculoos::prelude::*;

use super::{NextStep, Report, fallback, receipt};
use crate::agent::{
    ElementTrace, KNOWLEDGE_TRACE_EVENT, KnowledgeChange, KnowledgeTrace, TRACES_SHOWN, Trace, TraceName,
};

fn fr() -> Localizer {
    Localizer::new(Some("fr"))
}

fn full() -> Report {
    Report {
        title: "Slide 4 : fond bleu nuit".into(),
        facts: vec!["titre en blanc".into(), "surtitre bleu clair".into()],
        slide: Some("s-4".into()),
        swatch: Some("#00154e".into()),
        why: Some("Le modèle `content` n'a pas de fond : rectangle pleine page ajouté.".into()),
        actions: vec![NextStep { label: "Autre couleur".into(), prompt: Some("Essaie un vert sapin".into()) }],
    }
}

#[test]
fn receipt_full_matches_snapshot() {
    let slide = SlideRef { id: "s-4".into(), hash: "0123456789abcdef0123456789abcdef".into() };
    let s = receipt("report-1", &full(), Some(&slide), &[], &fr());
    assert_that!(s.live).is_false();
    insta::assert_json_snapshot!(s);
}

#[test]
fn receipt_minimal_has_no_disclosure_nor_actions() {
    let spec = Report {
        title: "Fait".into(),
        facts: vec!["ok".into()],
        slide: None,
        swatch: None,
        why: None,
        actions: vec![],
    };
    let json = serde_json::to_string(&receipt("report-1", &spec, None, &[], &fr())).unwrap();
    assert_that!(json).does_not_contain("Disclosure");
    assert_that!(json).does_not_contain("suggest");
}

#[test]
fn receipt_action_sends_its_prompt_or_label() {
    let mut spec = full();
    spec.actions.push(NextStep { label: "Plus grand".into(), prompt: None });
    let json = serde_json::to_string(&receipt("report-1", &spec, None, &[], &fr())).unwrap();
    assert_that!(json).contains("Essaie un vert sapin");
    assert_that!(json.matches("Plus grand").count()).is_equal_to(2);
}

#[test]
fn receipt_fallback_takes_first_sentence_as_title() {
    let s = fallback("report-1", "La slide 4 a un fond bleu nuit. Le titre est blanc.", &[], &[], &fr()).unwrap();
    let json = serde_json::to_string(&s).unwrap();
    assert_that!(json).contains("\"title\":\"La slide 4 a un fond bleu nuit.\"");
    assert_that!(json).contains("Le titre est blanc.");
}

#[test]
fn receipt_fallback_does_not_split_on_a_decimal_point() {
    let s = fallback("report-1", "Le titre passe à 4.5 cm. Le reste suit.", &[], &[], &fr()).unwrap();
    assert_that!(serde_json::to_string(&s).unwrap()).contains("\"title\":\"Le titre passe à 4.5 cm.\"");
}

#[test]
fn receipt_fallback_without_terminator_takes_the_whole_line() {
    let s = fallback("report-1", "Fond posé\nPuis le titre", &[], &[], &fr()).unwrap();
    let json = serde_json::to_string(&s).unwrap();
    assert_that!(json).contains("\"title\":\"Fond posé\"");
    assert_that!(json).contains("Puis le titre");
}

#[test]
fn receipt_fallback_long_first_sentence_keeps_it_whole_in_why() {
    let long = format!("{}.", "mot ".repeat(60).trim());
    let s = fallback("report-1", &long, &[], &[], &fr()).unwrap();
    let json = serde_json::to_string(&s).unwrap();
    assert_that!(json).contains("…");
    assert_that!(json).contains(&long);
}

#[test]
fn receipt_fallback_why_is_capped() {
    let long = format!("Titre. {}", "x".repeat(crate::agent::WHY_MAX * 2));
    let s = fallback("report-1", &long, &[], &[], &fr()).unwrap();
    let json = serde_json::to_string(&s).unwrap();
    assert_that!(json.len()).is_less_than(crate::agent::WHY_MAX + 2000);
}

#[test]
fn receipt_fallback_without_narration_is_none() {
    assert_that!(fallback("report-1", "   ", &[], &[], &fr())).is_none();
}

/// t-458 : une slide sans page rendue (son rendu a échoué, le dernier rendu installé ne la connaît
/// pas) donne un reçu sans référence de slide, et non une erreur (avant t-450 : l'échec du rendu
/// de la miniature faisait échouer `report`).
#[test]
fn report_surface_on_a_slide_without_a_rendered_page_has_no_slide_reference() {
    let mut s = crate::lib_tests_support::session_with_fixture();
    let mut deck = s.deck().clone();
    let mut slide = deck.slides[0].clone();
    slide.id = "s-sans-page".into();
    deck.slides.push(slide);
    // Les sources changent sans rendu : le rendu installé reste celui d'avant, sans cette slide.
    s.doc.sources.apply(deck, "Sans rendu", None).unwrap();
    let spec = Report { slide: Some("s-sans-page".into()), ..full() };
    let r = s.report_surface("report-1", &spec, &[]).unwrap();
    for surface in [&r.surface, r.plain.as_ref().unwrap()] {
        let json = serde_json::to_value(surface).unwrap();
        let messages = json["messages"].as_array().unwrap();
        let mut components = messages.iter().filter_map(|m| m["updateComponents"]["components"].as_array()).flatten();
        let card = components.find(|c| c["id"] == "card").unwrap();
        assert_that!(card["component"].as_str()).is_equal_to(Some("Receipt"));
        assert_that!(card.get("slide")).is_none();
        assert_that!(card["title"].as_str()).is_equal_to(Some(full().title.as_str()));
    }
}

/// The receipt card of `surface`, as JSON.
fn card(surface: &crate::agent::forms::Surface) -> serde_json::Value {
    let json = serde_json::to_value(surface).unwrap();
    let messages = json["messages"].as_array().unwrap();
    let mut components = messages.iter().filter_map(|m| m["updateComponents"]["components"].as_array()).flatten();
    components.find(|c| c["id"] == "card").unwrap().clone()
}

/// The fact texts of `surface`'s receipt card.
fn card_facts(surface: &crate::agent::forms::Surface) -> Vec<String> {
    card(surface)["facts"].as_array().unwrap().iter().map(|f| f.as_str().unwrap().to_owned()).collect()
}

#[test]
fn fallback_lists_the_guide_writes_as_facts() {
    let s = fallback("report-1", "Guide écrit.", &["guide 1".into()], &[], &fr()).unwrap();
    assert_that!(card_facts(&s)).is_equal_to(vec!["guide 1".to_owned()]);
}

#[test]
fn fallback_without_narration_titles_the_first_guide_write() {
    let s = fallback("report-1", "  ", &["guide 1".into(), "guide 2".into()], &[], &fr()).unwrap();
    let title = card(&s)["title"].as_str().map(str::to_owned);
    assert_that!((title, card_facts(&s))).is_equal_to((Some("guide 1".to_owned()), vec!["guide 2".to_owned()]));
}

#[test]
fn report_surface_appends_the_guide_writes_after_four_facts() {
    let mut s = crate::lib_tests_support::session_with_fixture();
    let spec = Report { facts: vec!["a".into(), "b".into(), "c".into(), "d".into()], slide: None, ..full() };
    let r = s.report_surface("report-1", &spec, &["guide".into()]).unwrap();
    assert_that!(card_facts(&r.surface)).is_equal_to(["a", "b", "c", "d", "guide"].map(String::from).to_vec());
}

fn element(name: &str) -> ElementTrace {
    ElementTrace {
        slide: "s-1".into(),
        element: format!("e-{name}"),
        name: TraceName::Text(name.into()),
        changes: 1,
        removed: false,
        data: false,
    }
}

fn trace(name: &str) -> Trace {
    Trace::Element(element(name))
}

/// A knowledge file trace of `f-{name}`, named `name`.
fn file(name: &str, change: KnowledgeChange) -> Trace {
    Trace::Knowledge(KnowledgeTrace { file: format!("f-{name}"), name: name.into(), change })
}

/// The components of a surface, as JSON.
fn components(s: &crate::agent::Surface) -> Vec<serde_json::Value> {
    let json = serde_json::to_value(s).unwrap();
    json["messages"][1]["updateComponents"]["components"].as_array().cloned().unwrap_or_default()
}

/// The `component` type of each `trace-N` component, in order.
fn trace_kinds(s: &crate::agent::Surface) -> Vec<String> {
    components(s)
        .iter()
        .filter(|c| c["id"].as_str().is_some_and(|id| id.starts_with("trace-")))
        .map(|c| c["component"].as_str().unwrap_or_default().to_owned())
        .collect()
}

fn minimal() -> Report {
    Report { title: "Fait".into(), facts: vec!["ok".into()], slide: None, swatch: None, why: None, actions: vec![] }
}

#[test]
fn receipt_one_trace_button_per_element() {
    let s = receipt("report-1", &minimal(), None, &[trace("a"), trace("b")], &fr());
    assert_that!(trace_kinds(&s)).is_equal_to(vec!["Button".to_owned(), "Button".to_owned()]);
}

#[test]
fn receipt_removed_trace_is_caption() {
    let s =
        receipt("report-1", &minimal(), None, &[Trace::Element(ElementTrace { removed: true, ..element("a") })], &fr());
    assert_that!(trace_kinds(&s)).is_equal_to(vec!["Text".to_owned()]);
}

#[test]
fn receipt_more_than_six_traces_adds_a_more_caption() {
    let traces: Vec<Trace> = (0..8).map(|i| trace(&format!("t{i}"))).collect();
    let s = receipt("report-1", &minimal(), None, &traces, &fr());
    let more = components(&s).into_iter().find(|c| c["id"] == "traces-more").map(|c| c["text"].clone());
    assert_that!((trace_kinds(&s).len(), more)).is_equal_to((TRACES_SHOWN, Some(serde_json::json!("et 2 autres"))));
}

#[test]
fn receipt_plain_copy_keeps_trace_buttons() {
    let mut s = crate::test_support::session();
    s.begin_turn(1, "consigne");
    let style: oku_slides_core::Op = serde_json::from_value(serde_json::json!(
        { "op": "set_style", "slide": "s-libre", "element": "e-fond", "style": {} }))
    .unwrap();
    s.apply_by_agent("agent", vec![style], None).unwrap();
    let spec = Report { actions: vec![NextStep { label: "Encore".into(), prompt: None }], ..minimal() };
    let built = s.report_surface("report-1", &spec, &[]).unwrap();
    let plain = built.plain.unwrap();
    assert_that!((trace_kinds(&built.surface), trace_kinds(&plain)))
        .is_equal_to((vec!["Button".to_owned()], vec!["Button".to_owned()]));
}

#[rstest::rstest]
#[case::one_change(ElementTrace { changes: 1, ..element("Ventes") }, "Ventes : 1 modification")]
#[case::two_changes(ElementTrace { changes: 2, ..element("Ventes") }, "Ventes : 2 modifications")]
#[case::data(ElementTrace { changes: 3, data: true, ..element("Ventes") }, "Ventes : données modifiées")]
#[case::removed(ElementTrace { removed: true, data: true, ..element("Ventes") }, "Ventes : n'existe plus")]
fn receipt_trace_labels_fr(#[case] t: ElementTrace, #[case] expected: &str) {
    let s = receipt("report-1", &minimal(), None, &[Trace::Element(t)], &fr());
    let shown = components(&s)
        .into_iter()
        .find(|c| c["id"] == "trace-0")
        .map(|c| if c["component"] == "Button" { c["label"].clone() } else { c["text"].clone() });
    assert_that!(shown).is_equal_to(Some(serde_json::json!(expected)));
}

/// The `trace-N` component of `s`.
fn chip(s: &crate::agent::Surface, i: usize) -> Option<serde_json::Value> {
    let id = format!("trace-{i}");
    components(s).into_iter().find(|c| c["id"] == id.as_str())
}

#[test]
fn receipt_knowledge_chip_is_button_with_file() {
    let s = receipt("report-1", &minimal(), None, &[file("Market", KnowledgeChange::Edited)], &fr());
    let shown = chip(&s, 0).map(|c| (c["component"].clone(), c["label"].clone(), c["action"]["event"].clone()));
    assert_that!(shown).is_equal_to(Some((
        serde_json::json!("Button"),
        serde_json::json!("Market : modifié"),
        serde_json::json!({ "name": KNOWLEDGE_TRACE_EVENT, "context": { "file": "f-Market" } }),
    )));
}

#[rstest::rstest]
#[case::created(KnowledgeChange::Created, "Market : créé")]
#[case::moved(KnowledgeChange::Moved, "Market : déplacé")]
#[case::imported(KnowledgeChange::Imported, "Market : importé")]
fn receipt_knowledge_labels_fr(#[case] change: KnowledgeChange, #[case] expected: &str) {
    let s = receipt("report-1", &minimal(), None, &[file("Market", change)], &fr());
    assert_that!(chip(&s, 0).map(|c| c["label"].clone())).is_equal_to(Some(serde_json::json!(expected)));
}

#[test]
fn receipt_deleted_file_is_caption() {
    let s = receipt("report-1", &minimal(), None, &[file("Market", KnowledgeChange::Deleted)], &fr());
    let shown = chip(&s, 0).map(|c| (c["component"].clone(), c["text"].clone()));
    assert_that!(shown).is_equal_to(Some((serde_json::json!("Text"), serde_json::json!("Market : supprimé"))));
}

#[test]
fn receipt_chips_capped_across_kinds() {
    let mut traces: Vec<Trace> = (0..5).map(|i| trace(&format!("t{i}"))).collect();
    traces.extend(["a", "b", "c"].map(|n| file(n, KnowledgeChange::Created)));
    let s = receipt("report-1", &minimal(), None, &traces, &fr());
    let more = components(&s).into_iter().find(|c| c["id"] == "traces-more").map(|c| c["text"].clone());
    let last = chip(&s, TRACES_SHOWN - 1).map(|c| c["action"]["event"]["context"]["file"].clone());
    assert_that!((trace_kinds(&s).len(), last, more)).is_equal_to((
        TRACES_SHOWN,
        Some(serde_json::json!("f-a")),
        Some(serde_json::json!("et 2 autres")),
    ));
}

#[test]
fn receipt_fallback_knowledge_writes_alone_make_a_receipt() {
    let s = fallback("report-1", "", &[], &[file("Market", KnowledgeChange::Created)], &fr());
    assert_that!(s.as_ref().map(trace_kinds)).is_equal_to(Some(vec!["Button".to_owned()]));
}

/// Whether the fallback receipt of `traces` alone carries message `key` (in `l`) as its title.
fn titled(traces: &[Trace], key: &str, l: &Localizer) -> bool {
    let json = serde_json::to_string(&fallback("report-1", "", &[], traces, l).unwrap()).unwrap();
    json.contains(&format!("\"title\":{}", serde_json::to_string(&l.tr(key)).unwrap()))
}

#[rstest::rstest]
#[case::french("fr")]
#[case::japanese("ja")]
fn receipt_fallback_titles_traces_by_kind(#[case] lang: &str) {
    let l = Localizer::new(Some(lang));
    let (knowledge, element) = (file("Market", KnowledgeChange::Edited), Trace::Element(element("a")));
    assert_that!(l.has("agent-trace-title-knowledge")).is_true();
    assert_that!(titled(std::slice::from_ref(&knowledge), "agent-trace-title-knowledge", &l)).is_true();
    assert_that!(titled(std::slice::from_ref(&element), "agent-trace-title", &l)).is_true();
    assert_that!(titled(&[element, knowledge], "agent-trace-title", &l)).is_true();
}
