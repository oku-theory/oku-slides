use std::collections::BTreeMap;

use oku_slides_data::{CellKey, DataCell, DataErrorKind, Table};
use oku_slides_render::{BaseCells, BaseRead};
use serde_json::json;
use speculoos::prelude::*;

use super::ListCache;

const BASE: &str = "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

/// A table over [`BASE`]: columns `c1` (`t`) and `c2` (`n`), rows `r0`, `r1`; `r0/c1` edited
/// in the overlay, `r1/c2` cleared.
fn table() -> Table {
    serde_json::from_value(json!({
        "generation": "g1",
        "columns": [{ "id": "c1", "name": "t", "type": "text" }, { "id": "c2", "name": "n", "type": "text" }],
        "rows": ["r0", "r1"],
        "base": { "id": BASE, "bytes": 10, "rows": 2, "columns": [] },
        "cells": { "r0/c1": "edited", "r1/c2": null }
    }))
    .unwrap_or_else(|e| panic!("table: {e}"))
}

fn key(row: &str, column: &str) -> CellKey {
    CellKey { row: row.into(), column: column.into() }
}

fn text(s: &str) -> DataCell {
    DataCell::Text(s.into())
}

/// The base cells of [`table`] the overlay does not hide.
fn read() -> BaseCells {
    let hex = BASE.trim_start_matches("sha256:").to_owned();
    let cells = BTreeMap::from([(key("r0", "c2"), text("b02")), (key("r1", "c1"), text("b11"))]);
    BaseCells { base: hex, cells }
}

fn columns() -> Vec<String> {
    vec!["c1".into(), "c2".into()]
}

#[test]
fn read_view_with_cached_cells_reads_overlay_then_cache() {
    let mut cache = ListCache::default();
    cache.absorb(&[read()]);
    let dataset = cache.read_view(&table(), &columns(), 0..2, usize::MAX).unwrap_or_else(|e| panic!("{e}"));
    assert_that!(dataset.source).is_equal_to(vec![
        vec![text("t"), text("n")],
        vec![text("edited"), text("b02")],
        vec![text("b11"), DataCell::Null],
    ]);
    assert_that!(dataset.ids).is_equal_to(vec![String::new(), "r0".into(), "r1".into()]);
}

#[test]
fn read_view_without_cached_cell_is_base_invalid() {
    let cache = ListCache::default();
    let err = cache.read_view(&table(), &columns(), 0..2, usize::MAX).map(|_| ()).unwrap_err();
    assert_that!(err.kind()).is_equal_to(DataErrorKind::BaseInvalid);
}

#[test]
fn read_view_after_clear_is_base_invalid() {
    let mut cache = ListCache::default();
    cache.absorb(&[read()]);
    cache.clear();
    let err = cache.read_view(&table(), &columns(), 0..2, usize::MAX).map(|_| ()).unwrap_err();
    assert_that!(err.kind()).is_equal_to(DataErrorKind::BaseInvalid);
}

#[test]
fn read_view_of_unknown_column_is_no_column() {
    let mut cache = ListCache::default();
    cache.absorb(&[read()]);
    let err = cache.read_view(&table(), &["c9".to_owned()], 0..2, usize::MAX).map(|_| ()).unwrap_err();
    assert_that!(err.kind()).is_equal_to(DataErrorKind::NoColumn);
}

#[test]
fn read_view_cuts_text_to_max_chars() {
    let mut cache = ListCache::default();
    cache.absorb(&[read()]);
    let dataset = cache.read_view(&table(), &["c1".to_owned()], 0..1, 3).unwrap_or_else(|e| panic!("{e}"));
    assert_that!(dataset.source[1]).is_equal_to(vec![text("edi")]);
}

#[test]
fn absorb_keeps_cells_of_earlier_reads() {
    let mut cache = ListCache::default();
    let mut first = read();
    first.cells.remove(&key("r1", "c1"));
    let mut second = read();
    second.cells.remove(&key("r0", "c2"));
    cache.absorb(&[first]);
    cache.absorb(&[second]);
    assert_that!(cache.read_view(&table(), &columns(), 0..2, usize::MAX).map(|_| ())).is_ok();
}
