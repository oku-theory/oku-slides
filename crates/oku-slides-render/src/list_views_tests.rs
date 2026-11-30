use std::collections::BTreeMap;
use std::ops::Range;
use std::sync::Arc;

use oku_slides_core::ops::{Op, SlotRef, Target, apply_all};
use oku_slides_core::{
    Deck, Issue, LIST_INVALID_MAX, ListItem, ParamValue, Params, RefusedCell, ResolvedList, ResolvedLists, ViewKey,
    WidgetRegistry, plan_views,
};
use oku_slides_data::{BaseId, BaseRef, CellKey, DataCell, DataError, DataId, Dataset, NewTable, Table};
use oku_slides_i18n::Message;
use serde_json::{Value, json};
use speculoos::prelude::*;

use super::{BaseCells, ReadLists, read_lists};
use crate::views::{BaseRead, Results, with_results};

/// The `test-list/fiche` element: one flat list `lignes` with a column of each kind.
const FICHE: &str = r#"{
    "name": "fiche",
    "category": "element",
    "params": [{ "name": "lignes", "type": "list", "item": [
        { "name": "t", "type": "plain" },
        { "name": "n", "type": "number", "min": 0, "max": 100 },
        { "name": "ch", "type": "choice", "values": ["bas", "haut"] },
        { "name": "r", "type": "rich" },
        { "name": "img", "type": "asset" },
        { "name": "f", "type": "flag" }
    ] }]
}"#;

const ASSET: &str = "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const OTHER_ASSET: &str = "sha256:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

/// The base registry, read from its frozen probe, plus [`FICHE`].
fn registry() -> WidgetRegistry {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../fixtures/widgets/builtin-registry.json");
    let mut probe: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let fiche: Value = serde_json::from_str(FICHE).unwrap();
    let pack = json!({ "namespace": "test-list", "kind": "widgets", "widgets": [fiche] });
    probe["packs"].as_array_mut().unwrap().push(pack);
    WidgetRegistry::from_probe(probe).unwrap()
}

fn did(id: &str) -> DataId {
    DataId::try_from(id.to_owned()).unwrap()
}

/// A row of [`fiche_table`]: its text, number, choice, rich, asset and flag cells.
type Row = (Value, Value, Value, Value, Value, Value);

fn row(t: &str) -> Row {
    (json!(t), json!(1.5), json!("bas"), json!("**gras**"), json!(ASSET), json!(true))
}

/// A table with a column of each kind (`t`, `n`, `ch`, `r`, `img`, `f`) and `rows` rows `r0`…
fn fiche_table(rows: &[Row]) -> NewTable {
    let column = |id: &str, ty: &str| json!({ "id": id, "name": id.to_uppercase(), "type": ty });
    let columns = [
        column("t", "text"),
        column("n", "number"),
        column("ch", "text"),
        column("r", "text"),
        column("img", "text"),
        column("f", "bool"),
    ];
    let rows: Vec<Value> = rows
        .iter()
        .enumerate()
        .map(|(i, (t, n, ch, r, img, f))| json!({ "id": format!("r{i}"), "cells": [t, n, ch, r, img, f] }))
        .collect();
    serde_json::from_value(json!({ "generation": "g", "columns": columns, "rows": rows })).unwrap()
}

/// Every schema column of [`FICHE`] mapped to the column of its name.
fn binding(data: &str) -> Value {
    json!({ "data": data, "fields": { "t": "t", "n": "n", "ch": "ch", "r": "r", "img": "img", "f": "f" } })
}

/// A deck with data `d` (`table`) and, on slide `s`, the element `l` (`test-list/fiche`)
/// whose list is bound by `binding`.
fn deck(table: NewTable, binding: Value) -> Deck {
    let mut deck = Deck::from_json(r#"{"slides":[{"id":"s","kind":"essentiel/content"}]}"#).unwrap();
    let element = serde_json::from_value(json!({ "id": "l", "kind": "test-list/fiche" })).unwrap();
    let slot = SlotRef { owner: Target { slide: "s".into(), element: None }, param: "blocks".into() };
    let ops = vec![
        Op::AddData { id: Some(did("d")), name: "d".into(), label: None, table: Some(table), sql: None },
        Op::AddElement { slot, index: None, defaults: false, element },
    ];
    apply_all(&mut deck, ops, &registry()).unwrap();
    let (_, blocks) = deck.slides[0].params.slots_mut().next().unwrap();
    blocks[0].params.set("lignes", ParamValue::Value(binding));
    deck
}

fn table_mut<'d>(deck: &'d mut Deck, id: &str) -> &'d mut Table {
    Arc::make_mut(deck.data.get_mut(&did(id)).unwrap()).table_mut().unwrap()
}

/// What [`read_lists`] reads of `deck`, and the plan's issues.
fn read(deck: &Deck, bases: Option<&dyn BaseRead>, results: &Results) -> (ReadLists, Vec<Issue>) {
    let registry = registry();
    let (plans, plan_issues) = plan_views(&with_results(deck, results), &registry);
    let has_asset = |id: &str| id == ASSET;
    (read_lists(deck, &registry, &plans, bases, results, &has_asset), plan_issues)
}

/// What the lists of `deck` resolve to, the plan's issues and the lists' own.
fn lists(deck: &Deck, bases: Option<&dyn BaseRead>, results: &Results) -> (ResolvedLists, Vec<Message>, Vec<Message>) {
    let (read, plan_issues) = read(deck, bases, results);
    let messages = |issues: Vec<Issue>| issues.into_iter().map(|i| i.message).collect();
    (read.lists, messages(plan_issues), messages(read.issues))
}

/// The refused cells [`read_lists`] lists for the view of `l` in `deck`, and their count.
fn refused(deck: &Deck) -> Option<(Vec<RefusedCell>, u32)> {
    read(deck, None, &Results::new()).0.refused.get(&key()).map(|r| (r.cells().to_vec(), r.count()))
}

/// A deck over `rows` rows `r0`… whose cell of `row` in column `column` is `cell`.
fn with_refused(rows: usize, cells: &[(&str, &str, DataCell)]) -> Deck {
    let rows: Vec<Row> = (0..rows).map(|_| row("a")).collect();
    let mut d = deck(fiche_table(&rows), binding("d"));
    for (row, column, cell) in cells {
        table_mut(&mut d, "d").cells.insert(CellKey { row: (*row).into(), column: (*column).into() }, cell.clone());
    }
    d
}

fn cell(row: &str, column: &str) -> RefusedCell {
    RefusedCell { row: row.into(), column: column.into() }
}

fn key() -> ViewKey {
    ViewKey { slide: "s".into(), element: "l".into(), param: "lignes".into() }
}

fn items(lists: &ResolvedLists) -> &[ListItem] {
    match lists.get(&key()) {
        Some(ResolvedList::Items(items)) => items,
        other => panic!("{other:?}"),
    }
}

/// The field names of each item.
fn fields(items: &[ListItem]) -> Vec<Vec<&str>> {
    items.iter().map(|i| i.values.iter().map(|(name, _)| name).collect()).collect()
}

fn invalid(column: &str, count: u32, row: &str) -> Message {
    Message::new("issue-list-cell-invalid")
        .arg("element", "l")
        .arg("column", column)
        .arg("count", count)
        .arg("row", row)
}

const ALL: [&str; 6] = ["f", "ch", "img", "n", "r", "t"];

fn all_but(field: &str) -> Vec<&'static str> {
    let mut all: Vec<&str> = ALL.into_iter().filter(|f| *f != field).collect();
    all.sort_unstable();
    all
}

fn sorted_all() -> Vec<&'static str> {
    all_but("")
}

/// Rows `r0` and `r1` read whole, `r1` with `cell` in place of its column `field`.
fn with_cell(field: &str, cell: Value) -> (ResolvedLists, Vec<Message>, Vec<Message>) {
    let mut bad = row("b");
    match field {
        "t" => bad.0 = cell,
        "ch" => bad.2 = cell,
        "r" => bad.3 = cell,
        "img" => bad.4 = cell,
        other => panic!("{other}"),
    }
    lists(&deck(fiche_table(&[row("a"), bad]), binding("d")), None, &Results::new())
}

/// The other fields of the bad row, and the other row, render.
fn assert_only_left_out(lists: &ResolvedLists, field: &str) {
    let items = items(lists);
    assert_that!(items.iter().map(|i| i.id.as_str()).collect::<Vec<_>>()).is_equal_to(vec!["r0", "r1"]);
    assert_that!(fields(items)).is_equal_to(vec![sorted_all(), all_but(field)]);
}

#[test]
fn list_view_renders_each_row_as_an_item() {
    let (lists, plan, issues) = lists(&deck(fiche_table(&[row("a"), row("b")]), binding("d")), None, &Results::new());
    let items = items(&lists);
    assert_that!(plan).is_empty();
    assert_that!(issues).is_empty();
    assert_that!(items[1].values.get("t")).is_equal_to(Some(&ParamValue::Text("b".into())));
    assert_that!(items[1].values.get("n")).is_equal_to(Some(&ParamValue::Value(json!(1.5))));
    assert_that!(items[1].values.get("f")).is_equal_to(Some(&ParamValue::Value(json!(true))));
    assert_that!(items[1].values.get("img")).is_equal_to(Some(&ParamValue::Text(ASSET.into())));
}

#[test]
fn list_view_choice_outside_options_is_absent_with_issue() {
    let (lists, _, issues) = with_cell("ch", json!("moyen"));
    assert_that!(issues).is_equal_to(vec![invalid("ch", 1, "r1")]);
    assert_only_left_out(&lists, "ch");
}

#[test]
fn list_view_plain_over_length_is_absent_with_issue() {
    let (lists, _, issues) = with_cell("t", json!("x".repeat(oku_slides_core::PLAIN_MAX + 1)));
    assert_that!(issues).is_equal_to(vec![invalid("t", 1, "r1")]);
    assert_only_left_out(&lists, "t");
}

#[test]
fn list_view_non_finite_number_is_absent_with_issue() {
    let mut d = deck(fiche_table(&[row("a"), row("b")]), binding("d"));
    let key = CellKey { row: "r1".into(), column: "n".into() };
    table_mut(&mut d, "d").cells.insert(key, DataCell::Number(f64::INFINITY));
    let (lists, _, issues) = lists(&d, None, &Results::new());
    assert_that!(issues).is_equal_to(vec![invalid("n", 1, "r1")]);
    assert_only_left_out(&lists, "n");
}

#[test]
fn list_view_rich_cell_renders_paragraphs() {
    let (lists, _, issues) = with_cell("r", json!("un **gras**\ndeux"));
    assert_that!(issues).is_empty();
    let Some(ParamValue::Rich(paragraphs)) = items(&lists)[1].values.get("r") else { panic!("not rich") };
    assert_that!(paragraphs).has_length(2);
    assert_that!(paragraphs[0].runs.iter().any(|r| r.t == "gras" && r.bold)).is_true();
}

#[test]
fn list_view_bad_rich_cell_is_absent_with_issue() {
    let over_paragraphs = "p\n".repeat(oku_slides_core::RICH_PARAGRAPHS_MAX + 1);
    // Over the bytes of a stored cell too: a base or a query result may still hold one.
    let over_bytes = "x".repeat(oku_slides_core::RICH_BYTES_MAX + 1);
    for bad in [over_paragraphs, over_bytes] {
        let mut d = deck(fiche_table(&[row("a"), row("b")]), binding("d"));
        let key = CellKey { row: "r1".into(), column: "r".into() };
        table_mut(&mut d, "d").cells.insert(key, DataCell::Text(bad));
        let (lists, _, issues) = lists(&d, None, &Results::new());
        assert_that!(issues).is_equal_to(vec![invalid("r", 1, "r1")]);
        assert_only_left_out(&lists, "r");
    }
}

#[test]
fn list_view_missing_asset_is_absent_with_issue() {
    let (lists, _, issues) = with_cell("img", json!(OTHER_ASSET));
    assert_that!(issues).is_equal_to(vec![invalid("img", 1, "r1")]);
    assert_only_left_out(&lists, "img");
}

#[test]
fn list_view_asset_traversal_value_is_absent_with_issue() {
    let (lists, _, issues) = with_cell("img", json!("../x"));
    assert_that!(issues).is_equal_to(vec![invalid("img", 1, "r1")]);
    assert_only_left_out(&lists, "img");
}

#[test]
fn list_view_retyped_column_is_absent_with_issue() {
    let mut d = deck(fiche_table(&[row("a"), row("b")]), binding("d"));
    // Retyped to number since the bind: its text cells no longer fit a plain field.
    table_mut(&mut d, "d").columns.iter_mut().find(|c| c.id == "t").unwrap().ty = oku_slides_data::ColumnType::Number;
    let (lists, _, issues) = lists(&d, None, &Results::new());
    assert_that!(issues).is_equal_to(vec![invalid("t", 2, "r0")]);
    assert_that!(fields(items(&lists))).is_equal_to(vec![all_but("t"), all_but("t")]);
}

#[test]
fn list_view_invalid_cell_cites_whole_row_id() {
    let long = "r".repeat(64);
    let mut t = fiche_table(&[row("a")]);
    t.rows[0].id = Some(long.clone());
    t.rows[0].cells[2] = DataCell::Text("moyen".into());
    let (_, _, issues) = lists(&deck(t, binding("d")), None, &Results::new());
    assert_that!(issues).is_equal_to(vec![invalid("ch", 1, &long)]);
}

#[test]
fn read_lists_refused_cells_raise_one_issue_per_column() {
    let over_bytes = "x".repeat(oku_slides_core::RICH_BYTES_MAX + 1);
    let mut d = deck(fiche_table(&[row("a"), row("b"), row("c"), row("d")]), binding("d"));
    let cells = &mut table_mut(&mut d, "d").cells;
    for r in ["r1", "r2", "r3"] {
        cells.insert(CellKey { row: r.into(), column: "r".into() }, DataCell::Text(over_bytes.clone()));
    }
    cells.insert(CellKey { row: "r2".into(), column: "ch".into() }, DataCell::Text("moyen".into()));
    let (lists, _, issues) = lists(&d, None, &Results::new());
    assert_that!(issues).is_equal_to(vec![invalid("ch", 1, "r2"), invalid("r", 3, "r1")]);
    assert_that!(items(&lists).len()).is_equal_to(4);
}

#[test]
fn list_view_after_column_rename_renders_same_items() {
    let d = deck(fiche_table(&[row("a"), row("b")]), binding("d"));
    let (before, _, _) = lists(&d, None, &Results::new());
    let mut renamed = d.clone();
    for c in &mut table_mut(&mut renamed, "d").columns {
        c.name = format!("{} renamed", c.name);
    }
    let (after, _, issues) = lists(&renamed, None, &Results::new());
    assert_that!(issues).is_empty();
    assert_that!(after).is_equal_to(before);
}

#[test]
fn list_view_over_empty_data_renders_empty_without_issue() {
    let (lists, plan, issues) = lists(&deck(fiche_table(&[]), binding("d")), None, &Results::new());
    assert_that!(items(&lists).len()).is_equal_to(0);
    assert_that!(plan).is_empty();
    assert_that!(issues).is_empty();
}

#[test]
fn list_view_with_huge_cells_is_cut_with_issue() {
    let huge = "x".repeat(oku_slides_core::PLAIN_MAX + 1);
    let rows: Vec<Row> = (0..oku_slides_core::LIST_ITEMS_MAX + 4)
        .map(|_| {
            let mut r = row("a");
            r.0 = json!(huge);
            r
        })
        .collect();
    let (lists, plan, issues) = lists(&deck(fiche_table(&rows), binding("d")), None, &Results::new());
    let shown = oku_slides_core::LIST_ITEMS_MAX;
    let cut = Message::new("issue-list-cut").arg("element", "l").arg("shown", shown).arg("rows", shown + 4);
    assert_that!(plan).is_equal_to(vec![cut]);
    assert_that!(items(&lists).len()).is_equal_to(shown);
    let shown_count = u32::try_from(shown).unwrap_or(u32::MAX);
    assert_that!(issues).is_equal_to(vec![invalid("t", shown_count, "r0")]);
    assert_that!(fields(items(&lists))[shown - 1]).is_equal_to(all_but("t"));
}

/// Deck [`deck`] plus query data `q` over `d`, the list bound to `q`.
fn query_deck() -> Deck {
    let mut d = deck(fiche_table(&[row("a")]), binding("q"));
    let add = Op::AddData {
        id: Some(did("q")),
        name: "q".into(),
        label: None,
        table: None,
        sql: Some("SELECT * FROM d".into()),
    };
    apply_all(&mut d, vec![add], &registry()).unwrap();
    d
}

/// The result of `q`: `d`'s table, its column `drop` left out.
fn result(drop: Option<&str>) -> Results {
    let d = query_deck();
    let mut t = d.data.get(&did("d")).unwrap().table().unwrap().clone();
    if let Some(drop) = drop {
        t.columns.retain(|c| c.id != drop);
    }
    Results::from([(did("q"), Some(t))])
}

#[test]
fn list_view_over_query_result_resolves() {
    let (lists, plan, issues) = lists(&query_deck(), None, &result(None));
    assert_that!(plan).is_empty();
    assert_that!(issues).is_empty();
    assert_that!(fields(items(&lists))).is_equal_to(vec![sorted_all()]);
}

#[test]
fn list_view_over_pending_query_has_no_items() {
    let (lists, _, issues) = lists(&query_deck(), None, &Results::from([(did("q"), None)]));
    assert_that!(items(&lists).len()).is_equal_to(0);
    assert_that!(issues).is_empty();
}

#[test]
fn list_view_query_dropping_column_is_absent_with_issue() {
    let (lists, plan, issues) = lists(&query_deck(), None, &result(Some("ch")));
    let missing = Message::new("issue-view-column-missing").arg("element", "l").arg("column", "ch");
    assert_that!(plan).is_equal_to(vec![missing]);
    assert_that!(issues).is_empty();
    assert_that!(fields(items(&lists))).is_equal_to(vec![all_but("ch")]);
}

/// Deck [`deck`] with `d` over a base of its rows, `r0`'s `t` edited in the overlay.
fn based_deck() -> Deck {
    let mut d = deck(fiche_table(&[row("a"), row("b")]), binding("d"));
    let t = table_mut(&mut d, "d");
    t.cells =
        t.cells.iter().filter(|(k, _)| k.row == "r0" && k.column == "t").map(|(k, v)| (k.clone(), v.clone())).collect();
    t.base = Some(BaseRef { id: base_id(), bytes: 10, rows: 2, columns: Vec::new() });
    d
}

fn base_id() -> BaseId {
    BaseId::try_from(ASSET.to_owned()).unwrap()
}

/// A base reader answering `row("base")` for every row asked.
struct RowBase;

impl BaseRead for RowBase {
    fn read_view(&self, _: &Table, columns: &[String], rows: Range<usize>, _: usize) -> Result<Dataset, DataError> {
        let (t, n, ch, r, img, f) = row("base");
        let cells: BTreeMap<&str, Value> =
            BTreeMap::from([("t", t), ("n", n), ("ch", ch), ("r", r), ("img", img), ("f", f)]);
        let header: Vec<Value> = columns.iter().map(|c| json!(c)).collect();
        let mut source = vec![header];
        source.extend(rows.map(|_| columns.iter().map(|c| cells[c.as_str()].clone()).collect()));
        Ok(serde_json::from_value(json!({ "source": source })).unwrap())
    }
}

#[test]
fn list_view_over_base_without_reader_is_pending() {
    let (lists, _, issues) = lists(&based_deck(), None, &Results::new());
    assert_that!(lists.get(&key())).is_equal_to(Some(&ResolvedList::Pending));
    assert_that!(issues).is_equal_to(vec![Message::new("issue-list-pending").arg("element", "l")]);
}

/// A base reader that has not read the base yet, as the session's cache before a render.
struct UnreadBase;

impl BaseRead for UnreadBase {
    fn read_view(&self, _: &Table, _: &[String], _: Range<usize>, _: usize) -> Result<Dataset, DataError> {
        Err(DataError::base_invalid("not read yet"))
    }
}

#[test]
fn list_view_over_base_its_reader_fails_is_pending() {
    let (lists, _, issues) = lists(&based_deck(), Some(&UnreadBase), &Results::new());
    assert_that!(lists.get(&key())).is_equal_to(Some(&ResolvedList::Pending));
    assert_that!(issues).is_equal_to(vec![Message::new("issue-list-pending").arg("element", "l")]);
}

#[test]
fn list_view_over_base_keeps_the_base_cells_it_read() {
    let d = based_deck();
    let registry = registry();
    let (plans, _) = plan_views(&d, &registry);
    let read = read_lists(&d, &registry, &plans, Some(&RowBase), &Results::new(), &|id| id == ASSET);
    assert_that!(read.issues).is_empty();
    let [BaseCells { base, cells }] = read.base_cells.as_slice() else { panic!("{:?}", read.base_cells) };
    assert_that!(base.as_str()).is_equal_to(base_id().hex());
    // Every mapped cell of both rows but the overlay's.
    assert_that!(cells.len()).is_equal_to(11);
    assert_that!(cells.contains_key(&CellKey { row: "r0".into(), column: "t".into() })).is_false();
    assert_that!(cells.get(&CellKey { row: "r1".into(), column: "t".into() }))
        .is_equal_to(Some(&DataCell::Text("base".into())));
}

#[test]
fn base_cells_round_trip_with_column_ids_of_any_name() {
    let cells = BaseCells {
        base: "ab".into(),
        cells: BTreeMap::from([(CellKey { row: "r0".into(), column: "total sales/2".into() }, DataCell::Number(2.0))]),
    };
    let json = serde_json::to_string(&cells).unwrap();
    assert_that!(serde_json::from_str::<BaseCells>(&json).unwrap()).is_equal_to(cells);
}

#[test]
fn list_view_cut_issue_is_localized() {
    use oku_slides_i18n::Localizer;
    let cases: [(&str, Vec<(&str, oku_slides_i18n::FluentValue<'_>)>); 2] = [
        (
            "issue-list-cell-invalid",
            vec![("element", "l".into()), ("column", "t".into()), ("count", 3.into()), ("row", "r1".into())],
        ),
        ("issue-list-pending", vec![("element", "l".into())]),
    ];
    let (en, fr) = (Localizer::new(Some("en")), Localizer::new(Some("fr")));
    for (key, args) in &cases {
        for locale in oku_slides_i18n::available() {
            let l = Localizer::new(Some(locale));
            assert_that!(l.has(key)).named(&format!("{locale}: {key}")).is_true();
            let text = l.tr_with(key, args);
            assert_that!(text.contains('{')).named(&format!("{locale}: {text}")).is_false();
        }
        assert_that!(fr.tr_with(key, args)).is_not_equal_to(en.tr_with(key, args));
    }
}

#[test]
fn bound_list_param_is_filled_by_resolve_views() {
    let d = deck(fiche_table(&[row("a")]), binding("d"));
    let out = crate::resolve_views(&d, &registry(), None, &Results::new(), &|id| id == ASSET);
    let element = &out.slides[0].params.slot("blocks").unwrap()[0];
    let Some(ParamValue::List(items)) = element.params.get("lignes") else { panic!("{:?}", element.params) };
    assert_that!(items.iter().map(|i| i.id.as_str()).collect::<Vec<_>>()).is_equal_to(vec!["r0"]);
    let _: &Params = &items[0].values;
}

#[test]
fn read_lists_refused_rich_cell_is_listed() {
    let over = DataCell::Text("x".repeat(oku_slides_core::RICH_BYTES_MAX + 1));
    let d = with_refused(2, &[("r1", "r", over)]);
    assert_that!(refused(&d)).is_equal_to(Some((vec![cell("r1", "r")], 1)));
}

#[test]
fn read_lists_out_of_range_number_is_listed_refused() {
    let d = with_refused(2, &[("r0", "n", DataCell::Number(101.0))]);
    assert_that!(refused(&d)).is_equal_to(Some((vec![cell("r0", "n")], 1)));
}

#[test]
fn read_lists_refused_choice_and_asset_cells_are_listed() {
    let d = with_refused(
        2,
        &[("r1", "ch", DataCell::Text("moyen".into())), ("r1", "img", DataCell::Text(OTHER_ASSET.into()))],
    );
    // Row order, then schema column order.
    let cells = vec![cell("r1", "ch"), cell("r1", "img")];
    assert_that!(refused(&d)).is_equal_to(Some((cells, 2)));
}

#[test]
fn read_lists_empty_cell_is_not_refused() {
    let d = with_refused(2, &[("r1", "n", DataCell::Null), ("r1", "r", DataCell::Null)]);
    assert_that!(refused(&d)).is_none();
}

#[test]
fn read_lists_refused_cells_past_the_cap_are_counted() {
    let cells: Vec<(String, DataCell)> = (0..150).map(|i| (format!("r{i}"), DataCell::Text("moyen".into()))).collect();
    let mut all: Vec<(&str, &str, DataCell)> = Vec::new();
    for (row, cell) in &cells {
        all.push((row, "ch", cell.clone()));
        all.push((row, "n", DataCell::Number(-1.0)));
    }
    let d = with_refused(150, &all);
    let Some((cells, count)) = refused(&d) else { panic!("no refused cells") };
    assert_that!(count).is_equal_to(300);
    assert_that!(cells).has_length(LIST_INVALID_MAX);
    assert_that!(cells[0]).is_equal_to(cell("r0", "n"));
    // The 256th in row order: row 127's second refused field.
    assert_that!(cells[LIST_INVALID_MAX - 1]).is_equal_to(cell("r127", "ch"));
}

#[test]
fn read_lists_refused_columns_raise_issues_in_schema_order() {
    // `n` comes before `ch` in the schema, after it by name.
    let d = with_refused(2, &[("r1", "ch", DataCell::Text("moyen".into())), ("r0", "n", DataCell::Number(-1.0))]);
    let (_, _, issues) = lists(&d, None, &Results::new());
    assert_that!(issues).is_equal_to(vec![invalid("n", 1, "r0"), invalid("ch", 1, "r1")]);
}

/// A base reader answering a refused number (`n` = -1) for every row asked, even past the
/// table's rows.
struct RefusingBase;

impl BaseRead for RefusingBase {
    fn read_view(&self, _: &Table, columns: &[String], rows: Range<usize>, _: usize) -> Result<Dataset, DataError> {
        let (t, _, ch, r, img, f) = row("base");
        let cells: BTreeMap<&str, Value> =
            BTreeMap::from([("t", t), ("n", json!(-1.0)), ("ch", ch), ("r", r), ("img", img), ("f", f)]);
        let header: Vec<Value> = columns.iter().map(|c| json!(c)).collect();
        let mut source = vec![header];
        source.extend(rows.map(|_| columns.iter().map(|c| cells[c.as_str()].clone()).collect()));
        Ok(serde_json::from_value(json!({ "source": source })).unwrap())
    }
}

#[test]
fn read_lists_view_that_does_not_resolve_lists_no_refused_cells() {
    let d = based_deck();
    let registry = registry();
    let (mut plans, _) = plan_views(&d, &registry);
    // A plan past the table's two rows: the third row has no id, the view does not resolve.
    plans[0].rows = 0..3;
    let read = read_lists(&d, &registry, &plans, Some(&RefusingBase), &Results::new(), &|id| id == ASSET);
    assert_that!(read.lists.get(&key())).is_equal_to(Some(&ResolvedList::Items(Vec::new())));
    assert_that!(read.refused.is_empty()).is_true();
}
