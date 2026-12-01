use std::collections::BTreeSet;

use oku_slides_chart::ChartLabels;
use oku_slides_data::{CellRead, ColumnType, DataCell, DataErrorKind, DataId, TableOp};
use oku_slides_i18n::{FluentValue, Localize, Localizer, Message};
use serde_json::{Value, json};
use speculoos::prelude::*;

use crate::error::{DataFaultKind, OpErrorKind};
use crate::ops::{Op, apply_all};
use crate::prepare::{Origin, PrepareCtx, Prepared, prepare_ops};
use crate::test_registry::with_list;
use crate::{Deck, DeckReplica, Issue, ListBinding, ParamValue, RichFault};

/// A counter drawing `d1`, `d2`… and skipping taken ids.
fn counter() -> impl FnMut(&dyn Fn(&str) -> bool) -> String {
    let mut n = 0;
    move |taken| loop {
        n += 1;
        let id = format!("d{n}");
        if !taken(&id) {
            return id;
        }
    }
}

fn op(v: Value) -> Op {
    serde_json::from_value(v).unwrap_or_else(|e| panic!("invalid op: {e}"))
}

fn prepare(deck: &Deck, ops: Vec<Op>) -> Result<Prepared, (OpErrorKind, String)> {
    prepare_from(deck, ops, Origin::External)
}

/// Prepares `ops` as a stored deck's own content, lifted tolerantly.
fn prepare_stored(deck: &Deck, ops: Vec<Op>) -> Result<Prepared, (OpErrorKind, String)> {
    prepare_from(deck, ops, Origin::Stored)
}

fn prepare_from(deck: &Deck, ops: Vec<Op>, origin: Origin) -> Result<Prepared, (OpErrorKind, String)> {
    let registry = with_list();
    let labels = ChartLabels::default();
    let mut ids = counter();
    let mut ctx = PrepareCtx {
        deck,
        registry: &registry,
        labels: &labels,
        ids: &mut ids,
        origin,
        frontier: None,
        now: time::OffsetDateTime::UNIX_EPOCH,
    };
    prepare_ops(ops, &mut ctx).map_err(|e| (e.kind(), e.localize(&fr())))
}

/// Prepares then applies `ops`; the refusal's kind and French message.
fn run(deck: &mut Deck, ops: Vec<Value>) -> Result<Prepared, (OpErrorKind, String)> {
    let prepared = prepare(deck, ops.into_iter().map(op).collect())?;
    apply_all(deck, prepared.ops.clone(), &with_list())
        .map_err(|e| (e.op_error().kind(), e.op_error().localize(&fr())))?;
    Ok(prepared)
}

/// Prepares `ops` as stored content, then applies them; panics on a refusal.
fn stored(deck: &mut Deck, ops: Vec<Value>) -> Prepared {
    let prepared = prepare_stored(deck, ops.into_iter().map(op).collect()).unwrap_or_else(|e| panic!("refused: {e:?}"));
    apply_all(deck, prepared.ops.clone(), &with_list()).unwrap_or_else(|e| panic!("apply: {e:?}"));
    prepared
}

fn ok(deck: &mut Deck, ops: Vec<Value>) -> Prepared {
    run(deck, ops).unwrap_or_else(|e| panic!("refused: {e:?}"))
}

/// Refused at prepare or apply, the deck unchanged.
fn refused(deck: &mut Deck, ops: Vec<Value>) -> (OpErrorKind, String) {
    let before = deck.clone();
    let err = run(deck, ops).map(drop).expect_err("the batch should be refused");
    assert_that!(*deck).is_equal_to(before);
    err
}

fn fr() -> Localizer {
    Localizer::new(Some("fr"))
}

fn q(s: &str) -> FluentValue<'static> {
    FluentValue::from(oku_slides_data::quoted(s))
}

const FRAME: &str = r#""frame":{"x":0,"y":0,"w":1,"h":1}"#;

/// A blank slide `s` holding `f` and `g` (`liste`, no items) and `p` (`plan`, nested).
fn deck() -> Deck {
    let json = format!(
        r#"{{"slides":[{{"id":"s","kind":"essentiel/blank","params":{{"elements":[
            {{"id":"f","kind":"test-el/liste",{FRAME}}},
            {{"id":"g","kind":"test-el/liste",{FRAME}}},
            {{"id":"p","kind":"test-el/plan",{FRAME},"params":{{"etapes":[{{"id":"e1","titre":"Un"}}]}}}}]}}}}]}}"#
    );
    Deck::from_json(&json).unwrap()
}

fn target(element: &str) -> Value {
    json!({ "slide": "s", "element": element })
}

fn set_list(element: &str, items: Value) -> Value {
    let mut op = json!({ "op": "set_param", "target": target(element), "param": "etapes" });
    op["value"] = items;
    op
}

fn add_liste(id: &str, params: Value, defaults: bool) -> Value {
    let mut op = json!({ "op": "add_element", "slot": { "owner": { "slide": "s" }, "param": "elements" },
        "defaults": defaults, "element": { "id": id, "kind": "test-el/liste", "frame": { "x": 0, "y": 0, "w": 1, "h": 1 } } });
    op["element"]["params"] = params;
    op
}

fn edit(element: &str, change: Value) -> Value {
    let mut op = json!({ "op": "edit_list", "target": target(element), "param": "etapes" });
    op["change"] = change;
    op
}

fn params_of<'d>(deck: &'d Deck, element: &str) -> &'d crate::Params {
    &deck.slides[0].locate(element).unwrap_or_else(|| panic!("no element {element}")).element.params
}

fn binding(deck: &Deck, element: &str) -> ListBinding {
    match params_of(deck, element).get("etapes") {
        Some(ParamValue::Value(v)) => ListBinding::from_value(v).unwrap_or_else(|| panic!("not a binding: {v}")),
        other => panic!("not a binding: {other:?}"),
    }
}

/// The row ids of data `data`.
fn row_ids(deck: &Deck, data: &DataId) -> Vec<String> {
    deck.data[data].table().unwrap().rows.iter().map(str::to_owned).collect()
}

/// The cell of row `row` under the schema column `field` of `element`'s binding.
fn cell(deck: &Deck, element: &str, row: &str, field: &str) -> DataCell {
    let b = binding(deck, element);
    let table = deck.data[&b.data].table().unwrap();
    match table.cell(row, &b.fields[field]) {
        CellRead::Overlay(c) => c.clone(),
        CellRead::Null | CellRead::Cleared => DataCell::Null,
        CellRead::Base => panic!("base cell"),
    }
}

fn text(s: &str) -> DataCell {
    DataCell::Text(s.to_owned())
}

/// `deck` with `f` bound to a lifted data of rows `a`, `b`, `c` (texte `A`, `B`, `C`).
fn bound() -> Deck {
    let mut deck = deck();
    let items = json!([{ "id": "a", "texte": "A" }, { "id": "b", "texte": "B" }, { "id": "c", "texte": "C" }]);
    ok(&mut deck, vec![set_list("f", items)]);
    deck
}

/// The data edit `prepared` rewrote the one list edit into.
fn change_of(prepared: &Prepared) -> TableOp {
    match prepared.ops.as_slice() {
        [Op::EditData { change, .. }] => change.clone(),
        other => panic!("one edit_data expected: {other:?}"),
    }
}

#[test]
fn add_element_with_inline_list_lifts_to_data() {
    let mut deck = deck();
    let items = json!([{ "id": "a", "date": "2020", "texte": "Go", "note": [{ "runs": [{ "t": "x", "bold": true }] }],
        "fait": true }]);
    let prepared = ok(&mut deck, vec![add_liste("h", json!({ "etapes": items }), false)]);
    assert_that!(matches!(prepared.ops.as_slice(), [Op::PutViewData { .. }, Op::AddElement { .. }])).is_true();
    let b = binding(&deck, "h");
    let data = &deck.data[&b.data];
    assert_that!(data.name.as_str()).is_equal_to("etapes");
    assert_that!(data.inline).is_true();
    assert_that!(row_ids(&deck, &b.data)).is_equal_to(vec!["a".to_owned()]);
    assert_that!(cell(&deck, "h", "a", "date")).is_equal_to(text("2020"));
    assert_that!(cell(&deck, "h", "a", "texte")).is_equal_to(text("Go"));
    assert_that!(cell(&deck, "h", "a", "note")).is_equal_to(text("**x**"));
    assert_that!(cell(&deck, "h", "a", "fait")).is_equal_to(DataCell::Bool(true));
}

#[test]
fn set_param_inline_list_lifts() {
    let mut deck = deck();
    ok(&mut deck, vec![set_list("f", json!([{ "id": "a", "texte": "Un" }, { "id": "b", "date": "2021" }]))]);
    let b = binding(&deck, "f");
    assert_that!(row_ids(&deck, &b.data)).is_equal_to(vec!["a".to_owned(), "b".to_owned()]);
    assert_that!(cell(&deck, "f", "a", "texte")).is_equal_to(text("Un"));
    // A column left out takes its default, as `set_param` of an inline list did.
    assert_that!(cell(&deck, "f", "b", "texte")).is_equal_to(text("Nouvelle étape"));
    assert_that!(cell(&deck, "f", "b", "date")).is_equal_to(text("2021"));
}

#[test]
fn replace_element_inline_list_lifts() {
    let replace = |items: Value| {
        json!({ "op": "replace_element", "slide": "s", "element": { "id": "f", "kind": "test-el/liste",
            "frame": { "x": 0, "y": 0, "w": 1, "h": 1 }, "params": { "etapes": items } } })
    };
    // Sole user of its inline data: replaced in place.
    let mut deck = bound();
    let old = binding(&deck, "f").data;
    ok(&mut deck, vec![replace(json!([{ "id": "z", "texte": "Z" }]))]);
    assert_that!(binding(&deck, "f").data).is_equal_to(&old);
    assert_that!(row_ids(&deck, &old)).is_equal_to(vec!["z".to_owned()]);
    assert_that!(deck.data.len()).is_equal_to(1);
    // Shared with `g`: a new data, the shared one unchanged.
    let mut deck = bound();
    let shared = binding(&deck, "f").data;
    ok(&mut deck, vec![json!({ "op": "bind_data", "target": target("g"), "param": "etapes", "data": shared })]);
    ok(&mut deck, vec![replace(json!([{ "id": "z", "texte": "Z" }]))]);
    let new = binding(&deck, "f").data;
    assert_that!(new).is_not_equal_to(&shared);
    assert_that!(row_ids(&deck, &new)).is_equal_to(vec!["z".to_owned()]);
    assert_that!(row_ids(&deck, &shared)).is_equal_to(vec!["a".to_owned(), "b".to_owned(), "c".to_owned()]);
}

#[test]
fn add_slide_inline_list_lifts() {
    let mut deck = deck();
    let slide = json!({ "id": "t", "kind": "test/chrono", "params": { "etapes": [
        { "id": "a", "note": [{ "runs": [{ "t": "Un" }] }] }] } });
    ok(&mut deck, vec![json!({ "op": "add_slide", "slide": slide })]);
    let Some(ParamValue::Value(v)) = deck.slide("t").unwrap().params.get("etapes") else { panic!("no binding") };
    let b = ListBinding::from_value(v).unwrap();
    let table = deck.data[&b.data].table().unwrap();
    assert_that!(table.cell("a", &b.fields["note"])).is_equal_to(CellRead::Overlay(&text("Un")));
    assert_that!(table.cell("a", &b.fields["suite"])).is_equal_to(CellRead::Null);
}

#[test]
fn new_element_list_default_becomes_data_named_after_param() {
    let mut deck = deck();
    ok(&mut deck, vec![add_liste("h", json!({}), true)]);
    let b = binding(&deck, "h");
    assert_that!(deck.data[&b.data].name.as_str()).is_equal_to("etapes");
    let rows = row_ids(&deck, &b.data);
    assert_that!(rows).has_length(1);
    assert_that!(cell(&deck, "h", &rows[0], "date")).is_equal_to(text("2019"));
    assert_that!(cell(&deck, "h", &rows[0], "texte")).is_equal_to(text("Nouvelle étape"));
}

/// The default's rows get the ids Typst gives its items, `d0`, `d1`…, as a nested list's do.
#[test]
fn new_element_list_default_rows_take_ids_d0_onwards() {
    let mut deck = deck();
    ok(&mut deck, vec![add_liste("h", json!({}), true)]);
    let b = binding(&deck, "h");
    assert_that!(row_ids(&deck, &b.data)).is_equal_to(vec!["d0".to_owned()]);
}

#[test]
fn new_element_without_defaults_gets_no_list() {
    let mut deck = deck();
    ok(&mut deck, vec![add_liste("h", json!({}), false)]);
    assert_that!(params_of(&deck, "h").get("etapes")).is_none();
    assert_that!(deck.data.is_empty()).is_true();
}

#[test]
fn second_lift_draws_etapes_2() {
    let mut deck = deck();
    ok(&mut deck, vec![add_liste("h", json!({}), true), add_liste("i", json!({}), true)]);
    let name = |e: &str| deck.data[&binding(&deck, e).data].name.clone();
    assert_that!(name("h")).is_equal_to("etapes".to_owned());
    assert_that!(name("i")).is_equal_to("etapes_2".to_owned());
}

#[test]
fn lift_repeated_item_id_draws_new_id() {
    let mut deck = deck();
    let items = json!([{ "id": "a", "texte": "1" }, { "id": "a", "texte": "2" }, { "id": "b", "texte": "3" },
        { "texte": "4" }]);
    ok(&mut deck, vec![set_list("f", items)]);
    let rows = row_ids(&deck, &binding(&deck, "f").data);
    assert_that!(rows.len()).is_equal_to(4);
    assert_that!(rows[0].as_str()).is_equal_to("a");
    let distinct: std::collections::BTreeSet<_> = rows.iter().collect();
    assert_that!(distinct.len()).is_equal_to(4);
    assert_that!(rows.iter().all(|r| oku_slides_data::valid_id(r))).is_true();
    assert_that!(cell(&deck, "f", &rows[1], "texte")).is_equal_to(text("2"));
}

#[test]
fn lift_invalid_item_id_is_refused() {
    let mut deck = deck();
    let items = json!([{ "id": "a", "texte": "1" }, { "id": "x/y", "texte": "2" }]);
    let (kind, message) = refused(&mut deck, vec![set_list("f", items)]);
    assert_that!(kind).is_equal_to(OpErrorKind::Data(DataErrorKind::IdInvalid));
    assert_that!(message).is_equal_to(fr().tr_with("data-id-invalid", &[("id", q("x/y"))]));
}

#[test]
fn inline_list_over_cap_is_refused_at_prepare() {
    let too_many: Vec<Value> = (0..257).map(|i| json!({ "id": format!("r{i}") })).collect();
    let err = prepare(&deck(), vec![op(set_list("f", Value::Array(too_many)))]).expect_err("over the cap");
    assert_that!(err.0).is_equal_to(OpErrorKind::DataRefused(DataFaultKind::ListTooLarge));
    assert_that!(err.1).is_equal_to(fr().tr_with("op-data-list-too-large", &[("max", 256.into())]));
    assert_that!(err.1).does_not_contain("op-data-list-too-large");
}

#[test]
fn inline_list_cell_over_its_bound_is_refused_at_prepare() {
    let long = "x".repeat(crate::PLAIN_MAX + 1);
    let err = prepare(&deck(), vec![op(set_list("f", json!([{ "id": "a", "texte": long }])))]).expect_err("too long");
    assert_that!(err.0).is_equal_to(OpErrorKind::ListBound);
    assert_that!(err.1).contains("texte");
}

#[test]
fn inline_list_on_shared_binding_makes_new_data() {
    let mut deck = bound();
    let shared = binding(&deck, "f").data;
    ok(&mut deck, vec![json!({ "op": "bind_data", "target": target("g"), "param": "etapes", "data": shared })]);
    ok(&mut deck, vec![set_list("f", json!([{ "id": "n", "texte": "N" }]))]);
    let new = binding(&deck, "f").data;
    assert_that!(new).is_not_equal_to(&shared);
    assert_that!(binding(&deck, "g").data).is_equal_to(&shared);
    assert_that!(row_ids(&deck, &shared)).is_equal_to(vec!["a".to_owned(), "b".to_owned(), "c".to_owned()]);
    assert_that!(cell(&deck, "g", "b", "texte")).is_equal_to(text("B"));
    assert_that!(row_ids(&deck, &new)).is_equal_to(vec!["n".to_owned()]);
}

#[test]
fn inline_list_on_sole_user_binding_replaces_in_place() {
    let mut deck = bound();
    let old = binding(&deck, "f");
    ok(&mut deck, vec![set_list("f", json!([{ "id": "n", "texte": "N" }]))]);
    let new = binding(&deck, "f");
    assert_that!(new.data).is_equal_to(&old.data);
    // Columns matched by name keep their ids.
    assert_that!(new.fields).is_equal_to(&old.fields);
    assert_that!(deck.data.len()).is_equal_to(1);
    assert_that!(row_ids(&deck, &old.data)).is_equal_to(vec!["n".to_owned()]);
}

#[test]
fn edit_list_set_field_becomes_set_cell() {
    let mut deck = bound();
    let b = binding(&deck, "f");
    let prepared =
        ok(&mut deck, vec![edit("f", json!({ "op": "set_field", "item": "b", "field": "texte", "value": "Bé" }))]);
    let expected = TableOp::SetCell { row: "b".into(), column: b.fields["texte"].clone(), value: text("Bé") };
    assert_that!(change_of(&prepared)).is_equal_to(expected);
    assert_that!(cell(&deck, "f", "b", "texte")).is_equal_to(text("Bé"));
    ok(&mut deck, vec![edit("f", json!({ "op": "set_field", "item": "b", "field": "fait", "value": true }))]);
    assert_that!(cell(&deck, "f", "b", "fait")).is_equal_to(DataCell::Bool(true));
    ok(&mut deck, vec![edit("f", json!({ "op": "set_field", "item": "b", "field": "texte", "value": null }))]);
    assert_that!(cell(&deck, "f", "b", "texte")).is_equal_to(DataCell::Null);
}

#[test]
fn edit_list_rich_paragraphs_store_markdown() {
    let mut deck = bound();
    let value = json!([{ "runs": [{ "t": "x", "italic": true }] }, { "runs": [{ "t": "y" }], "list": "bullet" }]);
    ok(&mut deck, vec![edit("f", json!({ "op": "set_field", "item": "a", "field": "note", "value": value }))]);
    assert_that!(cell(&deck, "f", "a", "note")).is_equal_to(text("*x*\n- y"));
}

#[test]
fn edit_list_rich_markdown_string_is_stored_parsed() {
    let mut deck = bound();
    let input = "**gras** et ==fond=={3}";
    ok(&mut deck, vec![edit("f", json!({ "op": "set_field", "item": "a", "field": "note", "value": input }))]);
    let parsed = crate::rich_markdown::markdown_to_paragraphs(input).unwrap();
    let stored = crate::rich_markdown::paragraphs_to_markdown(&parsed);
    assert_that!(cell(&deck, "f", "a", "note")).is_equal_to(text(&stored));
    assert_that!(stored.as_str()).is_equal_to(input);
}

#[test]
fn edit_list_insert_rich_markdown_string_is_stored_parsed() {
    let mut deck = bound();
    let input = "**gras** et ==fond=={3}";
    ok(&mut deck, vec![edit("f", json!({ "op": "insert", "id": "n", "values": { "note": input } }))]);
    assert_that!(cell(&deck, "f", "n", "note")).is_equal_to(text(input));
}

#[test]
fn edit_list_rich_bad_markdown_is_refused() {
    let mut deck = bound();
    let change = json!({ "op": "set_field", "item": "a", "field": "note", "value": "==x=={999}" });
    let (kind, message) = refused(&mut deck, vec![edit("f", change)]);
    assert_that!(kind).is_equal_to(OpErrorKind::RichMarkdown(RichFault::Highlight));
    assert_that!(message).is_equal_to(fr().tr_with("rich-markdown-invalid", &[("reason", "highlight".into())]));
}

#[test]
fn edit_list_insert_invalid_id_is_refused() {
    let mut deck = bound();
    let (kind, message) = refused(&mut deck, vec![edit("f", json!({ "op": "insert", "id": "a b" }))]);
    assert_that!(kind).is_equal_to(OpErrorKind::Data(DataErrorKind::IdInvalid));
    assert_that!(message).is_equal_to(fr().tr_with("data-id-invalid", &[("id", q("a b"))]));
}

#[test]
fn edit_list_insert_taken_id_is_refused() {
    let mut deck = bound();
    let (kind, _) = refused(&mut deck, vec![edit("f", json!({ "op": "insert", "id": "b" }))]);
    assert_that!(kind).is_equal_to(OpErrorKind::Data(DataErrorKind::IdTaken));
}

#[test]
fn edit_list_insert_after_row_orders_correctly() {
    let mut deck = bound();
    let insert = json!({ "op": "insert", "index": 1, "id": "n", "values": { "texte": "N" } });
    let prepared = ok(&mut deck, vec![edit("f", insert)]);
    let TableOp::InsertRow { id, after, cells } = change_of(&prepared) else { panic!("insert_row expected") };
    assert_that!(id).is_equal_to(Some("n".to_owned()));
    assert_that!(after).is_equal_to(Some("a".to_owned()));
    assert_that!(cells.get(&binding(&deck, "f").fields["texte"])).is_equal_to(Some(&text("N")));
    let data = binding(&deck, "f").data;
    assert_that!(row_ids(&deck, &data))
        .is_equal_to(vec!["a", "n", "b", "c"].into_iter().map(str::to_owned).collect::<Vec<_>>());
    ok(&mut deck, vec![edit("f", json!({ "op": "insert", "index": 0, "id": "m" }))]);
    ok(&mut deck, vec![edit("f", json!({ "op": "insert", "id": "z" }))]);
    let rows = row_ids(&deck, &data);
    assert_that!(rows.first().map(String::as_str)).is_equal_to(Some("m"));
    assert_that!(rows.last().map(String::as_str)).is_equal_to(Some("z"));
    // An inserted item takes its columns' defaults.
    assert_that!(cell(&deck, "f", "m", "texte")).is_equal_to(text("Nouvelle étape"));
}

#[test]
fn edit_list_insert_index_out_of_range_is_refused() {
    let mut deck = bound();
    let (kind, _) = refused(&mut deck, vec![edit("f", json!({ "op": "insert", "index": 4, "id": "n" }))]);
    assert_that!(kind).is_equal_to(OpErrorKind::IndexOutOfRange);
}

/// `deck` with `h` (`bornes`) whose `bornee` (1 to 2 items) is bound to the rows `items`.
fn bornes(items: Value) -> Deck {
    let mut deck = deck();
    let mut element = json!({ "id": "h", "kind": "test-el/bornes", "frame": { "x": 0, "y": 0, "w": 1, "h": 1 } });
    element["params"] = json!({});
    element["params"]["bornee"] = items;
    ok(
        &mut deck,
        vec![json!({ "op": "add_element", "slot": { "owner": { "slide": "s" }, "param": "elements" },
        "element": element })],
    );
    deck
}

fn edit_bornee(change: Value) -> Value {
    let mut op = json!({ "op": "edit_list", "target": target("h"), "param": "bornee" });
    op["change"] = change;
    op
}

#[test]
fn edit_list_insert_past_max_is_refused() {
    let mut deck = bornes(json!([{ "id": "a", "t": "A" }, { "id": "b", "t": "B" }]));
    let (kind, _) = refused(&mut deck, vec![edit_bornee(json!({ "op": "insert", "id": "c" }))]);
    assert_that!(kind).is_equal_to(OpErrorKind::ListBound);
}

#[test]
fn edit_list_remove_becomes_remove_row() {
    let mut deck = bound();
    let prepared = ok(&mut deck, vec![edit("f", json!({ "op": "remove", "item": "b" }))]);
    assert_that!(change_of(&prepared)).is_equal_to(TableOp::RemoveRow { row: "b".into() });
    let data = binding(&deck, "f").data;
    assert_that!(row_ids(&deck, &data)).is_equal_to(vec!["a".to_owned(), "c".to_owned()]);
    // At its `min`, a list keeps its last item.
    let mut deck = bornes(json!([{ "id": "a", "t": "A" }]));
    let (kind, _) = refused(&mut deck, vec![edit_bornee(json!({ "op": "remove", "item": "a" }))]);
    assert_that!(kind).is_equal_to(OpErrorKind::ListBound);
}

#[test]
fn edit_list_move_to_first_has_no_after() {
    let mut deck = bound();
    let prepared = ok(&mut deck, vec![edit("f", json!({ "op": "move", "item": "c", "to": 0 }))]);
    assert_that!(change_of(&prepared)).is_equal_to(TableOp::MoveRow { row: "c".into(), after: None });
    let data = binding(&deck, "f").data;
    assert_that!(row_ids(&deck, &data))
        .is_equal_to(vec!["c", "a", "b"].into_iter().map(str::to_owned).collect::<Vec<_>>());
    let prepared = ok(&mut deck, vec![edit("f", json!({ "op": "move", "item": "c", "to": 2 }))]);
    assert_that!(change_of(&prepared)).is_equal_to(TableOp::MoveRow { row: "c".into(), after: Some("b".into()) });
    assert_that!(row_ids(&deck, &data))
        .is_equal_to(vec!["a", "b", "c"].into_iter().map(str::to_owned).collect::<Vec<_>>());
}

#[test]
fn edit_list_move_to_same_place_keeps_order() {
    let mut deck = bound();
    let prepared = ok(&mut deck, vec![edit("f", json!({ "op": "move", "item": "b", "to": 1 }))]);
    assert_that!(change_of(&prepared)).is_equal_to(TableOp::MoveRow { row: "b".into(), after: Some("a".into()) });
    let data = binding(&deck, "f").data;
    assert_that!(row_ids(&deck, &data))
        .is_equal_to(vec!["a", "b", "c"].into_iter().map(str::to_owned).collect::<Vec<_>>());
    let (kind, _) = refused(&mut deck, vec![edit("f", json!({ "op": "move", "item": "b", "to": 3 }))]);
    assert_that!(kind).is_equal_to(OpErrorKind::IndexOutOfRange);
}

#[test]
fn edit_list_stale_row_is_refused() {
    let changes = [
        json!({ "op": "set_field", "item": "zz", "field": "texte", "value": "Z" }),
        json!({ "op": "remove", "item": "zz" }),
        json!({ "op": "move", "item": "zz", "to": 0 }),
    ];
    for change in changes {
        let mut deck = bound();
        let (kind, message) = refused(&mut deck, vec![edit("f", change)]);
        assert_that!(kind).is_equal_to(OpErrorKind::Data(DataErrorKind::NoRow));
        assert_that!(message).is_equal_to(fr().tr_with("data-no-row", &[("row", q("zz"))]));
    }
}

#[test]
fn edit_list_on_query_list_is_refused() {
    let mut deck = bound();
    let lifted = binding(&deck, "f").data;
    let sql = format!("SELECT * FROM {}", deck.data[&lifted].name);
    ok(&mut deck, vec![json!({ "op": "add_data", "id": "q", "name": "requete", "sql": sql })]);
    let query = json!({ "data": "q", "fields": { "texte": "texte" } });
    crate::ops::target_mut(&mut deck, &crate::ops::Target { slide: "s".into(), element: Some("g".into()) })
        .unwrap()
        .1
        .set("etapes", ParamValue::Value(query));
    let change = json!({ "op": "set_field", "item": "a", "field": "texte", "value": "Z" });
    let (kind, message) = refused(&mut deck, vec![edit("g", change)]);
    assert_that!(kind).is_equal_to(OpErrorKind::DataRefused(DataFaultKind::Derived));
    assert_that!(message).is_equal_to(fr().tr_with("op-data-derived", &[("data", q("q"))]));
}

#[test]
fn nested_list_edit_list_is_unchanged() {
    let mut deck = deck();
    let change = json!({ "op": "insert", "id": "e2", "values": { "titre": "Deux" } });
    let nested = json!({ "op": "insert", "id": "t1", "values": { "texte": "Tâche" } });
    let ops = vec![
        json!({ "op": "edit_list", "target": target("p"), "param": "etapes", "change": change }),
        json!({ "op": "edit_list", "target": target("p"), "param": "etapes/e1/taches", "change": nested }),
    ];
    let prepared = ok(&mut deck, ops.clone());
    assert_that!(prepared.ops).is_equal_to(ops.into_iter().map(op).collect::<Vec<_>>());
    let items = params_of(&deck, "p").list("etapes").unwrap();
    assert_that!(items.iter().map(|i| i.id.as_str()).collect::<Vec<_>>()).is_equal_to(vec!["e1", "e2"]);
    assert_that!(deck.data.is_empty()).is_true();
}

#[test]
fn inline_flat_list_reaching_apply_is_refused() {
    let items = json!([{ "id": "a", "texte": "A" }]);
    let ops = [
        set_list("f", items.clone()),
        add_liste("h", json!({ "etapes": items }), false),
        edit("f", json!({ "op": "insert", "id": "a" })),
    ];
    for raw in ops {
        let mut deck = deck();
        let before = deck.clone();
        let err = apply_all(&mut deck, vec![op(raw)], &with_list()).expect_err("an inline flat list is refused");
        assert_that!(err.op_error().kind()).is_equal_to(OpErrorKind::DataRefused(DataFaultKind::ListInline));
        let message = err.op_error().localize(&fr());
        assert_that!(message).is_equal_to(fr().tr_with("op-data-list-inline", &[("param", q("etapes"))]));
        assert_that!(deck).is_equal_to(before);
    }
}

#[test]
fn edit_list_insert_on_empty_flat_list_lifts_it() {
    let mut deck = deck();
    ok(&mut deck, vec![edit("f", json!({ "op": "insert", "id": "a", "values": { "texte": "A" } }))]);
    assert_that!(row_ids(&deck, &binding(&deck, "f").data)).is_equal_to(vec!["a".to_owned()]);
    assert_that!(cell(&deck, "f", "a", "texte")).is_equal_to(text("A"));
}

#[test]
fn set_kind_to_list_widget_seeds_its_default_as_data() {
    let mut deck = deck();
    let element = json!({ "id": "h", "kind": "base/text", "frame": { "x": 0, "y": 0, "w": 1, "h": 1 } });
    ok(
        &mut deck,
        vec![json!({ "op": "add_element", "slot": { "owner": { "slide": "s" }, "param": "elements" },
        "element": element })],
    );
    ok(&mut deck, vec![json!({ "op": "set_kind", "target": target("h"), "kind": "test-el/liste" })]);
    let b = binding(&deck, "h");
    assert_that!(deck.data[&b.data].name.as_str()).is_equal_to("etapes");
    let rows = row_ids(&deck, &b.data);
    assert_that!(cell(&deck, "h", &rows[0], "date")).is_equal_to(text("2019"));
}

#[test]
fn undo_of_lift_removes_data_and_binding_together() {
    let before = deck();
    let mut after = before.clone();
    ok(&mut after, vec![set_list("f", json!([{ "id": "a", "texte": "A" }]))]);
    let mut r = DeckReplica::new(&before, with_list()).unwrap();
    r.apply(&after, "Lift", None).unwrap();
    assert_that!(r.deck().0).is_equal_to(&after);
    assert_that!(r.undo().unwrap()).is_true();
    let undone = r.deck().0;
    assert_that!(undone.data.is_empty()).is_true();
    assert_that!(params_of(&undone, "f").get("etapes")).is_none();
    assert_that!(r.can_undo()).is_false();
}

#[test]
fn lifted_data_id_is_drawn_free() {
    let mut deck = bound();
    let first = binding(&deck, "f").data;
    ok(&mut deck, vec![set_list("g", json!([{ "id": "a" }]))]);
    assert_that!(binding(&deck, "g").data).is_not_equal_to(&first);
    assert_that!(deck.data.len()).is_equal_to(2);
}

/// The lift warning `key` for list `param`.
fn lift_warning(key: &'static str, param: &str) -> Message {
    Message::new(key).arg("param", param.to_owned())
}

/// The issue `message` on element `element` of slide `s`, checked to read differently in fr and en.
fn issue_on(element: &str, message: Message) -> Issue {
    let (fr, en) = (message.localize(&fr()), message.localize(&Localizer::new(Some("en"))));
    assert_that!(fr.as_str()).is_not_equal_to(en.as_str());
    assert_that!(fr.as_str()).does_not_contain(message.id());
    Issue { slide: Some("s".to_owned()), element: Some(element.to_owned()), message }
}

/// The cells of data column `name` of `element`'s binding, in row order.
fn column_cells(deck: &Deck, element: &str, param: &str, name: &str) -> (ColumnType, Vec<DataCell>) {
    let Some(ParamValue::Value(v)) = params_of(deck, element).get(param) else { panic!("{param} is not bound") };
    let b = ListBinding::from_value(v).unwrap_or_else(|| panic!("not a binding: {v}"));
    let table = deck.data[&b.data].table().unwrap();
    let column = table.columns.iter().find(|c| c.name == name).unwrap_or_else(|| panic!("no column {name}"));
    let cells = table
        .rows
        .iter()
        .map(|row| match table.cell(row, &column.id) {
            CellRead::Overlay(c) => c.clone(),
            CellRead::Null | CellRead::Cleared => DataCell::Null,
            CellRead::Base => panic!("base cell"),
        })
        .collect();
    (column.ty, cells)
}

/// An `add_element` of a `kind` element `id` on slide `s` with `params`.
fn add_kind(id: &str, kind: &str, params: &Value) -> Value {
    json!({ "op": "add_element", "slot": { "owner": { "slide": "s" }, "param": "elements" },
        "element": { "id": id, "kind": kind, "frame": { "x": 0, "y": 0, "w": 1, "h": 1 }, "params": params } })
}

#[test]
fn stored_lift_invalid_item_id_is_redrawn_and_warned() {
    let mut deck = deck();
    let items = json!([{ "id": "étape-1", "texte": "Création" }, { "id": "b", "texte": "Client" }]);
    let prepared = stored(&mut deck, vec![set_list("f", items)]);
    let rows = row_ids(&deck, &binding(&deck, "f").data);
    assert_that!(rows.len()).is_equal_to(2);
    assert_that!(rows[0].as_str()).is_not_equal_to("étape-1");
    assert_that!(oku_slides_data::valid_id(&rows[0])).is_true();
    assert_that!(rows[1].as_str()).is_equal_to("b");
    assert_that!(cell(&deck, "f", &rows[0], "texte")).is_equal_to(text("Création"));
    let message = lift_warning("issue-list-lift-ids-redrawn", "etapes").arg("count", 1_usize);
    assert_that!(prepared.warnings).is_equal_to(vec![issue_on("f", message)]);
}

#[test]
fn stored_lift_stale_column_is_kept_unmapped() {
    let mut deck = deck();
    let items = json!([
        { "id": "a", "texte": "Création", "notes": [{ "id": "n1", "n": "Une note" }] },
        { "id": "b", "texte": "Client" },
    ]);
    let prepared = stored(&mut deck, vec![set_list("f", items)]);
    let b = binding(&deck, "f");
    assert_that!(b.fields.contains_key("notes")).is_false();
    let table = deck.data[&b.data].table().unwrap();
    let names: Vec<&str> = table.columns.iter().map(|c| c.name.as_str()).collect();
    assert_that!(names).is_equal_to(vec!["date", "texte", "note", "fait", "notes"]);
    let (ty, cells) = column_cells(&deck, "f", "etapes", "notes");
    assert_that!(ty).is_equal_to(ColumnType::Text);
    let DataCell::Text(json) = &cells[0] else { panic!("notes of a: {:?}", cells[0]) };
    assert_that!(json.as_str()).contains("\"Une note\"");
    assert_that!(cells[1]).is_equal_to(DataCell::Null);
    assert_that!(cell(&deck, "f", "a", "texte")).is_equal_to(text("Création"));
    let message = lift_warning("issue-list-lift-column-kept", "etapes").arg("column", "notes".to_owned());
    assert_that!(prepared.warnings).is_equal_to(vec![issue_on("f", message)]);
}

#[test]
fn stored_lift_past_max_keeps_every_row() {
    let mut deck = deck();
    let rows: Vec<Value> = (0..300).map(|i| json!({ "id": format!("r{i}"), "t": format!("T{i}") })).collect();
    let prepared = stored(&mut deck, vec![add_kind("h", "test-el/bornes", &json!({ "bornee": rows }))]);
    let (_, cells) = column_cells(&deck, "h", "bornee", "t");
    assert_that!(cells.len()).is_equal_to(300);
    assert_that!(cells[299]).is_equal_to(text("T299"));
    assert_that!(prepared.warnings).is_empty();
}

#[test]
fn stored_lift_below_min_is_lifted() {
    // `bornee` needs one item at least: an external batch is refused, a stored deck's is lifted as it is.
    let external = prepare(&deck(), vec![op(add_kind("h", "test-el/bornes", &json!({ "bornee": [] })))]);
    assert_that!(external.map(drop).map_err(|e| e.0)).is_equal_to(Err(OpErrorKind::ListBound));
    let mut deck = deck();
    let prepared = stored(&mut deck, vec![add_kind("h", "test-el/bornes", &json!({ "bornee": [] }))]);
    assert_that!(params_of(&deck, "h").get("bornee")).is_none();
    assert_that!(prepared.warnings).is_empty();
}

#[test]
fn stored_lift_string_in_number_column_is_kept_beside_it() {
    let mut deck = deck();
    let rows = json!([{ "id": "a", "valeur": "abc" }, { "id": "b", "valeur": 4 }]);
    let prepared = stored(&mut deck, vec![add_kind("h", "test-el/mesures", &json!({ "lignes": rows }))]);
    assert_that!(column_cells(&deck, "h", "lignes", "valeur"))
        .is_equal_to((ColumnType::Number, vec![DataCell::Null, DataCell::Number(4.0)]));
    assert_that!(column_cells(&deck, "h", "lignes", "valeur_text"))
        .is_equal_to((ColumnType::Text, vec![text("abc"), DataCell::Null]));
    let b = lignes_binding(&deck);
    assert_that!(b.fields.keys().map(String::as_str).collect::<Vec<_>>()).is_equal_to(vec!["niveau", "valeur"]);
    let message = lift_warning("issue-list-lift-column-text", "lignes")
        .arg("column", "valeur".to_owned())
        .arg("kept", "valeur_text".to_owned());
    assert_that!(prepared.warnings).is_equal_to(vec![issue_on("h", message)]);
}

#[test]
fn stored_lift_number_text_column_name_taken_draws_a_suffix() {
    let mut deck = deck();
    let rows = json!([{ "id": "a", "valeur": true, "valeur_text": "ancienne" }, { "id": "b", "valeur": 2.50 }]);
    let prepared = stored(&mut deck, vec![add_kind("h", "test-el/mesures", &json!({ "lignes": rows }))]);
    let table = deck.data[&lignes_binding(&deck).data].table().unwrap();
    let names: Vec<&str> = table.columns.iter().map(|c| c.name.as_str()).collect();
    assert_that!(names).is_equal_to(vec!["niveau", "valeur", "valeur_text", "valeur_text_2"]);
    assert_that!(column_cells(&deck, "h", "lignes", "valeur_text_2").1).is_equal_to(vec![text("true"), DataCell::Null]);
    let kept = lift_warning("issue-list-lift-column-kept", "lignes").arg("column", "valeur_text".to_owned());
    let spilled = lift_warning("issue-list-lift-column-text", "lignes")
        .arg("column", "valeur".to_owned())
        .arg("kept", "valeur_text_2".to_owned());
    assert_that!(prepared.warnings).is_equal_to(vec![issue_on("h", kept), issue_on("h", spilled)]);
}

#[test]
fn stored_lift_repeated_item_id_is_redrawn_and_counted() {
    let mut deck = deck();
    let items = json!([{ "id": "a", "texte": "Un" }, { "id": "a", "texte": "Deux" }, { "id": "a", "texte": "Trois" }]);
    let prepared = stored(&mut deck, vec![set_list("f", items)]);
    let rows = row_ids(&deck, &binding(&deck, "f").data);
    assert_that!(rows.len()).is_equal_to(3);
    assert_that!(rows[0].as_str()).is_equal_to("a");
    assert_that!(rows.iter().collect::<BTreeSet<_>>().len()).is_equal_to(3);
    assert_that!(cell(&deck, "f", &rows[2], "texte")).is_equal_to(text("Trois"));
    let message = lift_warning("issue-list-lift-ids-redrawn", "etapes").arg("count", 2_usize);
    assert_that!(prepared.warnings).is_equal_to(vec![issue_on("f", message)]);
}

#[test]
fn stored_lift_past_max_rows_is_refused() {
    let max = oku_slides_data::limits::MAX_ROWS;
    let too_many = Value::Array(vec![json!({}); max + 1]);
    let err = prepare_stored(&deck(), vec![op(set_list("f", too_many))]).expect_err("past the data's row cap");
    assert_that!(err.0).is_equal_to(OpErrorKind::DataRefused(DataFaultKind::ListTooLarge));
    assert_that!(err.1).is_equal_to(fr().tr_with("op-data-list-too-large", &[("max", max.into())]));
}

#[test]
fn stored_lift_two_stale_keys_keep_first_seen_order() {
    let mut deck = deck();
    let items = json!([{ "id": "a", "texte": "Un", "zeta": "z" }, { "id": "b", "alpha": 1, "zeta": "y" }]);
    let prepared = stored(&mut deck, vec![set_list("f", items)]);
    let table = deck.data[&binding(&deck, "f").data].table().unwrap();
    let names: Vec<&str> = table.columns.iter().map(|c| c.name.as_str()).collect();
    assert_that!(names).is_equal_to(vec!["date", "texte", "note", "fait", "zeta", "alpha"]);
    assert_that!(column_cells(&deck, "f", "etapes", "alpha").1).is_equal_to(vec![DataCell::Null, text("1")]);
    let warning = |column: &str| {
        issue_on("f", lift_warning("issue-list-lift-column-kept", "etapes").arg("column", column.to_owned()))
    };
    assert_that!(prepared.warnings).is_equal_to(vec![warning("zeta"), warning("alpha")]);
}

/// The binding of `h`'s `lignes`.
fn lignes_binding(deck: &Deck) -> ListBinding {
    let Some(ParamValue::Value(v)) = params_of(deck, "h").get("lignes") else { panic!("lignes is not bound") };
    ListBinding::from_value(v).unwrap_or_else(|| panic!("not a binding: {v}"))
}

#[test]
fn stored_lift_choice_outside_is_stored_as_text() {
    let mut deck = deck();
    let rows = json!([{ "id": "a", "niveau": "moyen", "valeur": 2 }]);
    let prepared = stored(&mut deck, vec![add_kind("h", "test-el/mesures", &json!({ "lignes": rows }))]);
    assert_that!(column_cells(&deck, "h", "lignes", "niveau")).is_equal_to((ColumnType::Text, vec![text("moyen")]));
    assert_that!(column_cells(&deck, "h", "lignes", "valeur"))
        .is_equal_to((ColumnType::Number, vec![DataCell::Number(2.0)]));
    assert_that!(prepared.warnings).is_empty();
}

#[test]
fn stored_lift_cell_past_max_text_bytes_is_refused() {
    let long = "x".repeat(oku_slides_data::limits::MAX_TEXT_BYTES + 1);
    let err = prepare_stored(&deck(), vec![op(set_list("f", json!([{ "id": "a", "texte": long }])))])
        .expect_err("past the data cap");
    assert_that!(err.0).is_equal_to(OpErrorKind::ListBound);
    assert_that!(err.1).contains("texte");
}
