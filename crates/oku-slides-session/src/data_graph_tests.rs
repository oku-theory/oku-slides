use std::sync::Arc;

use oku_slides_data::sql::VersionRef;
use oku_slides_data::{Data, Source};
use oku_slides_i18n::{Localize, Localizer};
use serde_json::{Value, json};
use speculoos::prelude::*;

use super::{DataGraph, ReadEdge, ShowEdge, ViewKind};
use crate::derived::derived_tests::{TOP, apply, id, ventes, with_query};
use crate::derived::{Input, Reads, keyed_in};
use crate::session_view::session_view_tests::{LIST_LAYOUT, add_data};
use crate::tag_read::tag_read_tests::tag;
use crate::test_support::{fresh_dir, opened_on};
use crate::{QueryStatus, Session};

/// The graph of `s`, which shows no history.
fn graph(s: &Session) -> DataGraph {
    s.data_graph().unwrap_or_else(|| panic!("no graph outside history"))
}

/// The read edge `from` → `to` at `at`.
fn read(from: &str, to: &str, at: Option<VersionRef>) -> ReadEdge {
    ReadEdge { from: id(from), to: id(to), at }
}

/// The ids of the graph's data nodes, in order.
fn node_ids(g: &DataGraph) -> Vec<String> {
    g.data.iter().map(|n| n.row.id.clone()).collect()
}

/// The data node `data` of `g`.
fn node<'g>(g: &'g DataGraph, data: &str) -> &'g super::DataNode {
    g.data.iter().find(|n| n.row.id == data).unwrap_or_else(|| panic!("no node {data}"))
}

/// Writes the query data `data` (`name`, `sql`) as a merge would, no op checking it.
fn put_query(s: &mut Session, data: &str, name: &str, sql: &str) {
    let mut deck = s.deck().clone();
    let query =
        Data { name: name.to_owned(), label: None, inline: false, source: Source::Query { sql: sql.to_owned() } };
    deck.data.insert(id(data), Arc::new(query));
    s.doc.sources.apply(deck, "edit", None).unwrap_or_else(|e| panic!("edit: {e:?}"));
}

/// The roadmap deck, no data.
fn roadmap() -> (Session, tempfile::TempDir) {
    let dir = fresh_dir("oku-slides-data-graph-");
    let s = opened_on(dir.path());
    (s, dir)
}

/// The op adding to the slot `slot` of `slide` the element `element` of widget `kind`, its param
/// `param` naming `data`.
fn add_view(slide: &str, slot: &str, element: &str, kind: &str, param: &str, data: &str) -> Value {
    let value = match kind {
        "base/chart" => json!({ "data": data, "xAxis": { "type": "category" }, "series": [{ "type": "bar" }] }),
        _ => json!({ "data": data }),
    };
    json!({ "op": "add_element", "slot": { "owner": { "slide": slide }, "param": slot },
        "element": { "id": element, "kind": kind, "frame": { "x": 0, "y": 0, "w": 400, "h": 200 },
            "params": { param: value } } })
}

#[test]
fn graph_empty_deck() {
    let (s, _dir) = roadmap();
    let g = graph(&s);
    assert_that!(g.data).is_empty();
    assert_that!(g.slides).is_empty();
    assert_that!(g.reads).is_empty();
    assert_that!(g.shows).is_empty();
}

#[test]
fn graph_manual_only_has_no_edges() {
    let (mut s, _dir) = roadmap();
    apply(&mut s, vec![json!({ "op": "add_data", "id": "m", "name": "ventes", "table": ventes(&[("x", 1.0)]) })]);
    let g = graph(&s);
    assert_that!(node_ids(&g)).is_equal_to(vec!["m".to_owned()]);
    assert_that!(node(&g, "m").query_error).is_none();
    assert_that!(g.reads).is_empty();
    assert_that!(g.shows).is_empty();
}

#[test]
fn graph_chained_queries() {
    let (mut s, _dir) = with_query(TOP);
    apply(&mut s, vec![json!({ "op": "add_data", "id": "q2", "name": "suite", "sql": "SELECT a FROM top" })]);
    s.settle_queries();
    let g = graph(&s);
    assert_that!(node_ids(&g)).is_equal_to(vec!["m".to_owned(), "q".to_owned(), "q2".to_owned()]);
    assert_that!(g.reads).is_equal_to(vec![read("m", "q", None), read("q", "q2", None)]);
}

#[test]
fn graph_read_at_tag_and_previous() {
    let (mut s, _dir) = with_query(TOP);
    apply(&mut s, vec![tag("Q1")]);
    let sql = "SELECT * FROM ventes UNION ALL SELECT * FROM ventes AT (VERSION => 'Q1') \
        UNION ALL SELECT * FROM ventes AT (VERSION => PREVIOUS)";
    put_query(&mut s, "q2", "delta", sql);
    let g = graph(&s);
    let into_q2: Vec<&ReadEdge> = g.reads.iter().filter(|r| r.to == id("q2")).collect();
    let expected = [
        read("m", "q2", None),
        read("m", "q2", Some(VersionRef::Tag("Q1".to_owned()))),
        read("m", "q2", Some(VersionRef::Previous)),
    ];
    assert_that!(into_q2).is_equal_to(expected.iter().collect::<Vec<_>>());
}

#[test]
fn graph_read_at_serializes_its_kind() {
    let edges = [
        read("m", "q", None),
        read("m", "q", Some(VersionRef::Tag("Q1".into()))),
        read("m", "q", Some(VersionRef::Previous)),
    ];
    let json = serde_json::to_value(edges).unwrap_or_else(|e| panic!("{e}"));
    let at: Vec<Value> = json.as_array().into_iter().flatten().map(|e| e["at"].clone()).collect();
    assert_that!(at).is_equal_to(vec![
        Value::Null,
        json!({ "kind": "tag", "name": "Q1" }),
        json!({ "kind": "previous" }),
    ]);
}

#[test]
fn graph_duplicate_read_one_edge() {
    let (mut s, _dir) = with_query("SELECT a FROM ventes UNION ALL SELECT a FROM ventes");
    let g = graph(&s);
    assert_that!(g.reads).is_equal_to(vec![read("m", "q", None)]);
    // The same data read twice at one tag: still one edge.
    apply(&mut s, vec![tag("Q1")]);
    put_query(
        &mut s,
        "q2",
        "deux",
        "SELECT a FROM ventes AT (VERSION => 'Q1') UNION ALL SELECT a FROM ventes AT (VERSION => 'Q1')",
    );
    let g = graph(&s);
    let tagged = read("m", "q2", Some(VersionRef::Tag("Q1".to_owned())));
    assert_that!(g.reads.iter().filter(|r| r.to == id("q2")).collect::<Vec<_>>()).is_equal_to(vec![&tagged]);
}

#[test]
fn graph_case_insensitive_name() {
    let (s, _dir) = with_query("SELECT a FROM VENTES WHERE b > 0");
    assert_that!(graph(&s).reads).is_equal_to(vec![read("m", "q", None)]);
}

#[test]
fn graph_self_read_previous_dropped() {
    let (mut s, _dir) = with_query(TOP);
    apply(&mut s, vec![tag("Q1")]);
    put_query(&mut s, "q", "top", "SELECT a, b FROM ventes UNION ALL SELECT a, b FROM top AT (VERSION => PREVIOUS)");
    assert_that!(graph(&s).reads).is_equal_to(vec![read("m", "q", None)]);
}

#[test]
fn graph_missing_input_keeps_failed_node() {
    let (mut s, _dir) = with_query(TOP);
    put_query(&mut s, "q2", "perdu", "SELECT a FROM nowhere");
    s.settle_queries();
    let g = graph(&s);
    let failed = node(&g, "q2");
    assert_that!(failed.row.state).is_equal_to(Some(oku_slides_a2ui::DataState::Failed));
    assert_that!(failed.row.error).is_none();
    assert_that!(g.reads.iter().any(|r| r.to == id("q2"))).is_false();
    // The message the data pane shows, in the session's (French) locale.
    let statuses = s.query_statuses();
    let Some(QueryStatus::Failed(message)) = statuses.get(&id("q2")) else { panic!("q2 is not failed") };
    assert_that!(message.id()).is_equal_to("issue-data-query-missing-input");
    let fr = message.localize(&Localizer::new(Some("fr")));
    assert_that!(fr.as_str()).is_not_equal_to(message.localize(&Localizer::new(Some("en"))).as_str());
    assert_that!(failed.query_error.clone()).is_equal_to(Some(fr));
}

#[test]
fn graph_unparseable_sql_keeps_other_nodes() {
    let (mut s, _dir) = with_query(TOP);
    put_query(&mut s, "q2", "casse", "SELEC a FROM ventes");
    s.settle_queries();
    let g = graph(&s);
    assert_that!(node_ids(&g)).is_equal_to(vec!["m".to_owned(), "q".to_owned(), "q2".to_owned()]);
    assert_that!(node(&g, "q2").query_error).is_some();
    assert_that!(g.reads).is_equal_to(vec![read("m", "q", None)]);
}

#[test]
fn graph_ambiguous_name_has_no_edge() {
    let (mut s, _dir) = with_query(TOP);
    // A second data named `Ventes`, as a merge could leave it: `ventes` names no single data.
    let mut deck = s.deck().clone();
    let twin = Data { name: "Ventes".to_owned(), ..(*deck.data[&id("m")]).clone() };
    deck.data.insert(id("m2"), Arc::new(twin));
    s.doc.sources.apply(deck, "edit", None).unwrap_or_else(|e| panic!("edit: {e:?}"));
    s.settle_queries();
    let g = graph(&s);
    assert_that!(g.reads).is_empty();
    assert_that!(node_ids(&g)).is_equal_to(vec!["m".to_owned(), "m2".to_owned(), "q".to_owned()]);
    // The node says what the data pane says of the query.
    let q = s.deck().data[&id("q")].clone();
    let (_, pane) = s.query_page(&id("q"), &q, TOP);
    assert_that!(node(&g, "q").query_error).is_equal_to(pane.error);
}

#[test]
fn graph_rename_keeps_edges() {
    let (mut s, _dir) = with_query(TOP);
    apply(&mut s, vec![json!({ "op": "rename_data", "data": "m", "name": "sales" })]);
    let g = graph(&s);
    assert_that!(node(&g, "m").row.name.as_str()).is_equal_to("sales");
    assert_that!(g.reads).is_equal_to(vec![read("m", "q", None)]);
}

#[test]
fn graph_edges_match_run_inputs() {
    let (mut s, _dir) = with_query(TOP);
    apply(
        &mut s,
        vec![
            json!({ "op": "add_data", "id": "q2", "name": "suite", "sql": "SELECT t.a FROM top t JOIN ventes v ON t.a = v.a" }),
            json!({ "op": "add_data", "id": "q3", "name": "fin", "sql": "SELECT a FROM suite" }),
        ],
    );
    let mut no_tag = |_: &oku_slides_data::sql::VersionedInput| Ok(None);
    let order = keyed_in(s.deck(), Reads::Now(&mut no_tag));
    let mut run: Vec<ReadEdge> = order
        .iter()
        .filter_map(|(to, keyed)| keyed.as_ref().map(|k| (to, k)))
        .flat_map(|(to, k)| {
            k.inputs.iter().filter_map(move |(_, input)| match input {
                Input::Current(from) => Some(ReadEdge { from: from.clone(), to: to.clone(), at: None }),
                Input::AtTag { .. } => None,
            })
        })
        .collect();
    run.sort();
    assert_that!(run).has_length(4);
    assert_that!(graph(&s).reads).is_equal_to(run);
}

#[test]
fn graph_data_on_two_slides() {
    let (mut s, _dir) = with_query(TOP);
    apply(
        &mut s,
        vec![
            add_view("s-libre", "elements", "ch2", "base/chart", "option", "q"),
            add_view("s-libre", "elements", "tb", "base/table", "data", "m"),
            add_view("s-constat", "blocks", "ch3", "base/chart", "option", "q"),
        ],
    );
    let g = graph(&s);
    let slides: Vec<(&str, u32)> = g.slides.iter().map(|n| (n.slide.as_str(), n.number)).collect();
    assert_that!(slides).is_equal_to(vec![("s-constat", 4), ("s-libre", 7)]);
    let shows = vec![
        ShowEdge { data: id("q"), slide: "s-constat".to_owned(), count: 1 },
        ShowEdge { data: id("m"), slide: "s-libre".to_owned(), count: 1 },
        ShowEdge { data: id("q"), slide: "s-libre".to_owned(), count: 2 },
    ];
    assert_that!(g.shows).is_equal_to(shows);
}

#[test]
fn graph_view_kinds() {
    let (mut s, _dir) = with_query(TOP);
    s.set_widget(None, "liste", LIST_LAYOUT.into()).unwrap_or_else(|e| panic!("layout: {}", e.one_line()));
    apply(
        &mut s,
        vec![
            add_view("s-libre", "elements", "tb", "base/table", "data", "m"),
            json!({ "op": "add_slide", "slide": { "id": "s-liste", "kind": "deck-layouts/liste" } }),
            add_data("d9", &["t"], 2),
            json!({ "op": "bind_data", "target": { "slide": "s-liste" }, "param": "items", "data": "d9" }),
        ],
    );
    let g = graph(&s);
    let views: Vec<(&str, &str, ViewKind, &str)> = g
        .slides
        .iter()
        .flat_map(|n| n.views.iter().map(move |v| (n.slide.as_str(), v.element.as_str(), v.kind, v.data.as_str())))
        .collect();
    assert_that!(views).is_equal_to(vec![
        ("s-libre", "ch", ViewKind::Chart, "q"),
        ("s-libre", "tb", ViewKind::Table, "m"),
        ("s-liste", "s-liste", ViewKind::List, "d9"),
    ]);
}

#[test]
fn graph_256_data() {
    let (mut s, _dir) = roadmap();
    let ops: Vec<Value> = (0..oku_slides_data::limits::MAX_DATA)
        .map(|i| json!({ "op": "add_data", "id": format!("d{i:03}"), "name": format!("n{i:03}"), "table": ventes(&[("x", 1.0)]) }))
        .collect();
    apply(&mut s, ops);
    let g = graph(&s);
    assert_that!(g.data).has_length(256);
    let ids = node_ids(&g);
    let mut sorted = ids.clone();
    sorted.sort();
    assert_that!(ids).is_equal_to(sorted);
}

#[test]
fn graph_column_names_of_known_tables() {
    let (mut s, _dir) = with_query(TOP);
    put_query(&mut s, "q2", "perdu", "SELECT a FROM nowhere");
    s.settle_queries();
    let g = graph(&s);
    let names = |data| node(&g, data).column_names.clone();
    assert_that!(names("m")).is_equal_to(vec!["a".to_owned(), "b".to_owned()]);
    assert_that!(names("q")).is_equal_to(vec!["a".to_owned(), "b".to_owned()]);
    assert_that!(names("q2")).is_empty();
}

#[test]
fn graph_column_names_pending_query_none() {
    let (s, _dir) = with_query(TOP);
    assert_that!(node(&graph(&s), "q").column_names).is_empty();
}

#[test]
fn graph_column_names_bounded() {
    let (mut s, _dir) = roadmap();
    let columns: Vec<Value> = (0..12).map(|i| json!({ "id": format!("c{i}"), "name": format!("col{i}") })).collect();
    let cells: Vec<Value> = (0..12).map(|_| json!(1.0)).collect();
    let table = json!({ "generation": "g1", "columns": columns, "rows": [{ "id": "r0", "cells": cells }] });
    apply(&mut s, vec![json!({ "op": "add_data", "id": "w", "name": "wide", "table": table })]);
    let expected: Vec<String> = (0..super::NODE_COLUMNS).map(|i| format!("col{i}")).collect();
    assert_that!(node(&graph(&s), "w").column_names).is_equal_to(expected);
}

#[test]
fn graph_lang_is_the_deck_lang() {
    let (mut s, _dir) = roadmap();
    let before = graph(&s).lang;
    apply(&mut s, vec![json!({ "op": "set_deck_param", "key": "lang", "value": "de" })]);
    assert_that!((before, graph(&s).lang)).is_equal_to((None, Some("de".to_owned())));
}

#[test]
fn graph_none_in_history() {
    let (mut s, _dir) = with_query(TOP);
    s.history_open().unwrap_or_else(|e| panic!("history: {}", e.one_line()));
    assert_that!(s.data_graph()).is_none();
}

#[test]
fn graph_version_is_the_data_version() {
    let (mut s, _dir) = with_query(TOP);
    s.settle_queries();
    let g = graph(&s);
    let statuses = s.query_statuses();
    let deck = s.deck();
    for (data, found) in &deck.data {
        let expected = crate::data_revision::data_version(data, found, statuses.get(data));
        assert_that!(node(&g, data.as_str()).version).is_equal_to(expected);
    }
    let json = serde_json::to_value(&g).unwrap_or_else(|e| panic!("{e}"));
    assert_that!(json["data"][0]["version"].is_string()).is_true();
    assert_that!(json["data"][0]["id"]).is_equal_to(json!("m"));
}

/// Contract with the canvas: `fixtures/ui/data-graph.json`, which `ui/src/dataGraph.test.ts`
/// parses with the zod schema. `OKU_UPDATE_FIXTURES=1` rewrites it.
#[test]
fn graph_matches_the_ui_fixture() {
    let (mut s, _dir) = with_query(TOP);
    s.localizer = Arc::new(Localizer::new(Some("en")));
    apply(&mut s, vec![tag("Q1")]);
    let hostile = json!({ "op": "add_data", "id": "h", "name": "notes", "label": "<img src=x onerror=alert(1)>",
        "table": { "generation": "g1",
            "columns": [{ "id": "c1", "name": "<b onmouseover=alert(1)>" }, { "id": "c2", "name": "\"; DROP" }],
            "rows": [{ "id": "r0", "cells": ["<script>alert(1)</script>", 1.0] }] } });
    apply(&mut s, vec![hostile]);
    put_query(&mut s, "q2", "delta", "SELECT a FROM ventes AT (VERSION => PREVIOUS) UNION ALL SELECT a FROM top");
    put_query(&mut s, "q3", "perdu", "SELECT a FROM nowhere");
    s.settle_queries();
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../fixtures/ui/data-graph.json");
    let json = serde_json::to_string_pretty(&graph(&s)).unwrap_or_else(|e| panic!("{e}")) + "\n";
    if std::env::var_os("OKU_UPDATE_FIXTURES").is_some() {
        std::fs::write(path, &json).unwrap_or_else(|e| panic!("{e}"));
    }
    let fixture = std::fs::read_to_string(path).unwrap_or_default();
    assert_that!(fixture).named("OKU_UPDATE_FIXTURES=1 to regenerate").is_equal_to(json);
}
