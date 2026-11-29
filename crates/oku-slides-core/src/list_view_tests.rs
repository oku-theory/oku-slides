use std::time::Instant;

use oku_slides_data::{ColumnType, DataCell};
use serde_json::{Value, json};
use speculoos::prelude::*;

use super::*;
use crate::model::Deck;
use crate::params::ParamValue;
use crate::widget::ParamSchema;

/// A deck with slide `s` holding, in its `blocks`, element `l` of `kind` whose `param` is `value`.
fn deck(kind: &str, param: &str, value: &Value) -> Deck {
    let json = json!({ "slides": [{ "id": "s", "kind": "essentiel/content", "params": { "blocks": [
        { "id": "other", "kind": "base/text" },
        { "id": "l", "kind": kind, "params": { param: value } }
    ] } }, { "id": "s2", "kind": "essentiel/content" }] });
    Deck::from_json(&json.to_string()).unwrap()
}

fn key(param: &str) -> ViewKey {
    ViewKey { slide: "s".into(), element: "l".into(), param: param.into() }
}

fn items(n: usize) -> Vec<ListItem> {
    (0..n)
        .map(|i| {
            let mut values = Params::default();
            values.set("t", ParamValue::Text(format!("item {i}")));
            ListItem { id: format!("r{i}"), values }
        })
        .collect()
}

fn binding() -> Value {
    json!({ "data": "d", "fields": { "t": "c0" } })
}

fn param<'d>(deck: &'d Deck, name: &str) -> Option<&'d ParamValue> {
    deck.slides[0].params.slot("blocks").unwrap()[1].params.get(name)
}

#[test]
fn fill_lists_puts_items_in_place_of_the_binding() {
    let d = deck("test-el/bornes", "bornee", &binding());
    let lists = ResolvedLists::from([(key("bornee"), ResolvedList::Items(items(2)))]);
    let filled = fill_lists(&d, &lists);
    assert_that!(param(&filled, "bornee")).is_equal_to(Some(&ParamValue::List(items(2))));
}

#[test]
fn fill_lists_removes_an_empty_or_pending_list() {
    let d = deck("test-el/bornes", "bornee", &binding());
    for list in [ResolvedList::Items(Vec::new()), ResolvedList::Pending] {
        let filled = fill_lists(&d, &ResolvedLists::from([(key("bornee"), list)]));
        assert_that!(param(&filled, "bornee")).is_none();
    }
}

#[test]
fn fill_lists_leaves_nested_lists_alone() {
    let nested = json!([{ "id": "a", "titre": "Lancement", "taches": [{ "id": "t1", "texte": "Cadrer" }] }]);
    let d = deck("test-el/plan", "etapes", &nested);
    let before = param(&d, "etapes").cloned();
    // A forged entry naming the nested list: it holds no binding, so nothing changes.
    let lists = ResolvedLists::from([(key("etapes"), ResolvedList::Items(items(1)))]);
    let filled = fill_lists(&d, &lists);
    assert_that!(matches!(filled, Cow::Borrowed(_))).is_true();
    assert_that!(param(&filled, "etapes").cloned()).is_equal_to(before);
}

#[test]
fn fill_lists_without_a_named_binding_borrows_the_deck() {
    let d = deck("test-el/bornes", "bornee", &binding());
    let other = ViewKey { slide: "s2".into(), element: "s2".into(), param: "bornee".into() };
    let filled = fill_lists(&d, &ResolvedLists::from([(other, ResolvedList::Pending)]));
    assert_that!(matches!(filled, Cow::Borrowed(_))).is_true();
}

/// Measured, not bounded: the report records the time of one fill of 256 items.
#[test]
fn fill_lists_of_256_items_is_measured() {
    let d = deck("test-el/bornes", "bornee", &binding());
    let lists = ResolvedLists::from([(key("bornee"), ResolvedList::Items(items(256)))]);
    let start = Instant::now();
    let runs = 100_u32;
    for _ in 0..runs {
        let filled = fill_lists(&d, &lists);
        assert_that!(matches!(param(&filled, "bornee"), Some(ParamValue::List(l)) if l.len() == 256)).is_true();
    }
    println!("fill_lists, 256 items: {:?} per fill", start.elapsed() / runs);
}

fn column(ty: &Value) -> ParamSchema {
    let mut schema = json!({ "name": "c" });
    schema.as_object_mut().unwrap().extend(ty.as_object().unwrap().clone());
    serde_json::from_value(schema).unwrap()
}

fn text(s: &str) -> DataCell {
    DataCell::Text(s.to_owned())
}

const ASSET: &str = "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

#[test]
fn list_cell_converts_each_kind() {
    let any = |_: &str| true;
    let cell = |ty: Value, col: ColumnType, c: DataCell| list_cell(&column(&ty), col, &c, &any);
    assert_that!(cell(json!({ "type": "plain" }), ColumnType::Date, text("2019")))
        .is_equal_to(ListCell::Value(ParamValue::Text("2019".into())));
    assert_that!(cell(json!({ "type": "flag" }), ColumnType::Bool, DataCell::Bool(true)))
        .is_equal_to(ListCell::Value(ParamValue::Value(json!(true))));
    assert_that!(cell(json!({ "type": "number" }), ColumnType::Integer, DataCell::Number(3.0)))
        .is_equal_to(ListCell::Value(ParamValue::Value(json!(3.0))));
    assert_that!(cell(json!({ "type": "asset" }), ColumnType::Text, text(ASSET)))
        .is_equal_to(ListCell::Value(ParamValue::Text(ASSET.into())));
    assert_that!(cell(json!({ "type": "plain" }), ColumnType::Text, DataCell::Null)).is_equal_to(ListCell::Empty);
}

#[test]
fn list_cell_refuses_what_the_param_refuses() {
    let none = |_: &str| false;
    let any = |_: &str| true;
    let cell = |ty: Value, col: ColumnType, c: DataCell| list_cell(&column(&ty), col, &c, &any);
    let invalid = [
        cell(json!({ "type": "choice", "values": ["bas"] }), ColumnType::Text, text("haut")),
        cell(json!({ "type": "plain" }), ColumnType::Text, text(&"x".repeat(PLAIN_MAX + 1))),
        cell(json!({ "type": "number" }), ColumnType::Number, DataCell::Number(f64::INFINITY)),
        cell(json!({ "type": "number", "max": 2 }), ColumnType::Number, DataCell::Number(3.0)),
        cell(json!({ "type": "asset" }), ColumnType::Text, text("../x")),
        cell(json!({ "type": "flag" }), ColumnType::Text, text("true")),
        // A cell of the right shape in a column of another type: the column was retyped.
        cell(json!({ "type": "plain" }), ColumnType::Number, text("1")),
        list_cell(&column(&json!({ "type": "asset" })), ColumnType::Text, &text(ASSET), &none),
    ];
    for c in invalid {
        assert_that!(c).is_equal_to(ListCell::Invalid);
    }
}
