use oku_slides_core::Op;
use serde_json::{Value, json};
use speculoos::prelude::*;

use super::{ElementTrace, KnowledgeChange, KnowledgeTrace, Trace, TraceName};
use crate::Session;
use crate::test_support::{fresh_dir, opened_on, session};

fn op(v: Value) -> Op {
    let shown = v.to_string();
    serde_json::from_value(v).unwrap_or_else(|e| panic!("op {shown} : {e}"))
}

/// The body of `e-texte` (`s-libre`) set to `text`.
fn set_body(text: &str) -> Op {
    op(json!({ "op": "set_param", "target": { "slide": "s-libre", "element": "e-texte" }, "param": "body",
        "value": [{ "runs": [{ "t": text }] }] }))
}

/// The element traces of turn 1, in which the agent applied `ops`, one batch each.
fn traced(s: &mut Session, ops: Vec<Op>) -> Vec<ElementTrace> {
    s.begin_turn(1, "consigne");
    for o in ops {
        s.apply_by_agent("agent", vec![o], None).unwrap_or_else(|e| panic!("apply : {}", e.one_line()));
    }
    s.traces(1).iter().filter_map(|t| if let Trace::Element(e) = t { Some(e) } else { None }).cloned().collect()
}

/// The knowledge traces of turn 1, as (name, change).
fn files(s: &Session) -> Vec<(String, KnowledgeChange)> {
    s.traces(1)
        .iter()
        .filter_map(|t| if let Trace::Knowledge(k) = t { Some(k) } else { None })
        .map(|k| (k.name.clone(), k.change))
        .collect()
}

/// A write of `/a.md`, titled `title`.
fn write_titled(title: &str) -> Op {
    Op::KnowledgeWrite { path: "/a.md".into(), text: format!("---\ntype: Note\ntitle: {title}\n---\nbody\n"), id: None }
}

fn names(traces: &[ElementTrace]) -> Vec<TraceName> {
    traces.iter().map(|t| t.name.clone()).collect()
}

#[test]
fn traces_title_from_first_text() {
    let mut s = session();
    let traces = traced(&mut s, vec![set_body("  Ventes\n du  trimestre ")]);
    assert_that!(names(&traces)).is_equal_to(vec![TraceName::Text("Ventes du trimestre".into())]);
}

#[test]
fn traces_long_title_is_cut() {
    let mut s = session();
    let traces = traced(&mut s, vec![set_body(&"a".repeat(60))]);
    assert_that!(names(&traces)).is_equal_to(vec![TraceName::Text(format!("{}…", "a".repeat(39)))]);
}

#[test]
fn traces_without_text_name_the_kind() {
    let mut s = session();
    let style = op(json!({ "op": "set_style", "slide": "s-libre", "element": "e-fond", "style": {} }));
    let traces = traced(&mut s, vec![style]);
    let kind = traces.first().map(|t| match &t.name {
        TraceName::Kind { kind, .. } => kind.clone(),
        TraceName::Text(text) => format!("text {text}"),
    });
    assert_that!(kind).is_equal_to(Some(oku_slides_core::kinds::base::SHAPE.to_owned()));
}

#[test]
fn traces_removed_element_is_marked() {
    let mut s = session();
    let style = op(json!({ "op": "set_style", "slide": "s-libre", "element": "e-fond", "style": {} }));
    let remove = op(json!({ "op": "remove_element", "slide": "s-libre", "element": "e-fond" }));
    let traces = traced(&mut s, vec![style, remove]);
    assert_that!(traces.iter().map(|t| (t.removed, t.changes)).collect::<Vec<_>>()).is_equal_to(vec![(true, 2)]);
}

#[test]
fn traces_removed_named_element_keeps_its_text() {
    let mut s = session();
    let remove = op(json!({ "op": "remove_element", "slide": "s-libre", "element": "e-texte" }));
    let traces = traced(&mut s, vec![set_body("Ventes"), remove]);
    assert_that!(traces.iter().map(|t| (t.name.clone(), t.removed)).collect::<Vec<_>>())
        .is_equal_to(vec![(TraceName::Text("Ventes".into()), true)]);
}

#[test]
fn traces_elements_then_knowledge() {
    // A kept data dir: the agent's knowledge write is approved there.
    let data = fresh_dir("oku-slides-traces-");
    let mut s = opened_on(data.path());
    s.begin_turn(1, "consigne");
    s.apply_by_agent("agent", vec![write_titled("Market"), set_body("Ventes")], None)
        .unwrap_or_else(|e| panic!("apply : {}", e.one_line()));
    let file = s.deck().knowledge.keys().next().cloned().unwrap_or_default();
    let traces = s.traces(1);
    assert_that!(traces.len()).is_equal_to(2);
    assert_that!(matches!(traces.first(), Some(Trace::Element(e)) if e.element == "e-texte")).is_true();
    assert_that!(traces.get(1)).is_equal_to(Some(&Trace::Knowledge(KnowledgeTrace {
        file,
        name: "Market".into(),
        change: KnowledgeChange::Created,
    })));
}

#[test]
fn traces_file_gone_since_is_deleted_named_as_written() {
    let data = fresh_dir("oku-slides-traces-");
    let mut s = opened_on(data.path());
    s.begin_turn(1, "consigne");
    s.apply_by_agent("agent", vec![write_titled("Market")], None)
        .unwrap_or_else(|e| panic!("apply : {}", e.one_line()));
    s.end_turn();
    // The user undid the turn's write since.
    s.undo().unwrap_or_else(|e| panic!("undo : {}", e.one_line()));
    assert_that!(files(&s)).is_equal_to(vec![("Market".to_owned(), KnowledgeChange::Deleted)]);
}

#[test]
fn traces_long_file_title_is_cut() {
    let data = fresh_dir("oku-slides-traces-");
    let mut s = opened_on(data.path());
    s.begin_turn(1, "consigne");
    s.apply_by_agent("agent", vec![write_titled(&"m".repeat(60))], None)
        .unwrap_or_else(|e| panic!("apply : {}", e.one_line()));
    assert_that!(files(&s)).is_equal_to(vec![(format!("{}…", "m".repeat(39)), KnowledgeChange::Created)]);
}
