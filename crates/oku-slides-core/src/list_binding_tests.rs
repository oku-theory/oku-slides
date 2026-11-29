use oku_slides_data::{Column, DataId, NewTable};
use oku_slides_i18n::{FluentValue, Localize, Localizer};
use rstest::rstest;
use serde_json::{Value, json};
use speculoos::prelude::*;

use super::{ListBinding, list_bind_choices, list_fields};
use crate::error::{DataFaultKind, OpErrorKind};
use crate::model::Deck;
use crate::ops::{Op, apply_all};
use crate::test_registry::registry;
use crate::widget::ParamSchema;

fn did(id: &str) -> DataId {
    DataId::try_from(id.to_owned()).unwrap()
}

fn schema(columns: &Value) -> Vec<ParamSchema> {
    serde_json::from_value(columns.clone()).unwrap()
}

/// The columns `(id, name, type)`.
fn columns(columns: &[(&str, &str, &str)]) -> Vec<Column> {
    columns
        .iter()
        .map(|(id, name, ty)| serde_json::from_value(json!({ "id": id, "name": name, "type": ty })).unwrap())
        .collect()
}

fn table(cols: &[(&str, &str, &str)]) -> NewTable {
    let cols: Vec<Value> = cols.iter().map(|(id, name, ty)| json!({ "id": id, "name": name, "type": ty })).collect();
    serde_json::from_value(json!({ "generation": "g", "columns": cols, "rows": [] })).unwrap()
}

#[test]
fn from_value_reads_a_binding() {
    let binding = ListBinding::from_value(&json!({ "data": "d1", "fields": { "a": "c1" } })).unwrap();
    assert_that!(binding.data).is_equal_to(did("d1"));
    assert_that!(binding.fields.get("a").map(String::as_str)).is_equal_to(Some("c1"));
}

#[rstest]
#[case::unknown_field(json!({ "data": "d1", "fields": {}, "columns": ["c1"] }))]
#[case::field_not_text(json!({ "data": "d1", "fields": { "a": 5 } }))]
#[case::no_fields(json!({ "data": "d1" }))]
#[case::bad_data_id(json!({ "data": "d 1", "fields": {} }))]
#[case::items(json!([{ "id": "i1" }]))]
fn list_binding_with_unknown_field_is_rejected(#[case] value: Value) {
    assert_that!(ListBinding::from_value(&value)).is_none();
}

#[test]
fn list_binding_with_more_fields_than_columns_is_rejected() {
    let fields: serde_json::Map<String, Value> =
        (0..=oku_slides_data::limits::MAX_COLUMNS).map(|i| (format!("f{i}"), json!(format!("c{i}")))).collect();
    assert_that!(ListBinding::from_value(&json!({ "data": "d1", "fields": fields }))).is_none();
}

#[rstest]
#[case::plain_text("plain", "text", true)]
#[case::plain_date("plain", "date", true)]
#[case::plain_number("plain", "number", false)]
#[case::rich_text("rich", "text", true)]
#[case::rich_date("rich", "date", false)]
#[case::flag_bool("flag", "bool", true)]
#[case::flag_text("flag", "text", false)]
#[case::number_number("number", "number", true)]
#[case::number_integer("number", "integer", true)]
#[case::number_text("number", "text", false)]
#[case::asset_text("asset", "text", true)]
#[case::asset_bool("asset", "bool", false)]
fn list_fields_take_the_compatible_types(#[case] param: &str, #[case] column: &str, #[case] ok: bool) {
    let item = schema(&json!([{ "name": "x", "type": param }]));
    let result = list_fields(&item, &columns(&[("c1", "x", column)]));
    assert_that!(result.is_ok()).is_equal_to(ok);
}

#[test]
fn list_fields_of_a_choice_take_text() {
    let item = schema(&json!([{ "name": "x", "type": "choice", "values": ["a", "b"] }]));
    let fields = list_fields(&item, &columns(&[("c1", "x", "text")])).unwrap();
    assert_that!(fields.get("x").map(String::as_str)).is_equal_to(Some("c1"));
}

#[test]
fn list_fields_refusal_names_the_column_and_expected_types() {
    let item = schema(&json!([{ "name": "x", "type": "plain" }]));
    let err = list_fields(&item, &columns(&[("c1", "y", "text")])).unwrap_err();
    assert_that!(err.kind()).is_equal_to(OpErrorKind::DataRefused(DataFaultKind::ListColumn));
    let fr = Localizer::new(Some("fr"));
    let args = [("column", FluentValue::from("x")), ("expected", FluentValue::from("text-or-date"))];
    let message = err.localize(&fr);
    assert_that!(message).is_equal_to(fr.tr_with("op-data-list-column", &args));
    assert_that!(message).contains("texte ou dates");
    assert_that!(message).does_not_contain("text-or-date");
}

#[test]
fn list_fields_with_nested_column_is_refused() {
    let item = schema(&json!([{ "name": "taches", "type": "list", "item": [{ "name": "t", "type": "plain" }] }]));
    let err = list_fields(&item, &columns(&[("c1", "taches", "text")])).unwrap_err();
    assert_that!(err.kind()).is_equal_to(OpErrorKind::DataRefused(DataFaultKind::ListNested));
}

#[test]
fn list_bind_choices_excludes_incompatible_data() {
    let item = schema(&json!([{ "name": "titre", "type": "plain" }, { "name": "fait", "type": "flag" }]));
    let fit = || table(&[("c1", "titre", "text"), ("c2", "fait", "bool")]);
    let add = |id: &str, name: &str, table: NewTable| Op::AddData {
        id: Some(did(id)),
        name: name.to_owned(),
        label: None,
        table: Some(table),
        sql: None,
    };
    let query =
        Op::AddData { id: Some(did("d4")), name: "q".into(), label: None, table: None, sql: Some("SELECT 1".into()) };
    let mut deck = Deck::from_json(r#"{"slides":[{"id":"s","kind":"essentiel/content"}]}"#).unwrap();
    let ops = vec![
        add("d1", "fits", fit()),
        add("d2", "wrong", table(&[("c1", "titre", "text"), ("c2", "fait", "text")])),
        add("d3", "cut", fit()),
        query,
    ];
    apply_all(&mut deck, ops, &registry()).unwrap();
    deck.truncated.insert(did("d3"));
    assert_that!(list_bind_choices(&deck, &item, None)).is_equal_to(vec![did("d1")]);
    let current = ListBinding { data: did("d2"), fields: [("titre".to_owned(), "c1".to_owned())].into() };
    assert_that!(list_bind_choices(&deck, &item, Some(&current))).is_equal_to(vec![did("d1"), did("d2")]);
}
