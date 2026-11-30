//! Option of a `host` param: a `LoroMap` of opaque maps and LWW values.
//!
//! Chart and table options name deck data (`data.rs`); this app writes no rows in them. A
//! `dataset` an older writer stored inline is read back for the session to lift into deck data
//! (ADR-0016): app v12 (format 8) stored it as `{columns, rows}` containers, read here into
//! `{columns, ids, source}`; any other shape is read as an opaque map (`read.rs`).

use std::collections::HashSet;

use loro::{Container, LoroMap, LoroMovableList, LoroValue, ValueOrContainer};
use oku_slides_data::IdRepair;
use oku_slides_data::limits::{MAX_COLUMNS, MAX_ROWS};
use oku_slides_i18n::Message;
use serde_json::{Map, Value};
use snafu::ResultExt;

use super::read::{MAX_DEPTH, loro_to_json_at};
use super::schema::{CELLS, COLUMNS, Ctx, DATASET, ROWS};
use super::write::{Res, Writer, json_to_loro, map_at, set_value};
use crate::error::LoroSnafu;
use crate::validate::Issue;
use crate::validate_data::{data_issue, truncated};

/// Cells read at most in a format-8 `dataset` (rows × columns); beyond, rows are cut.
const MAX_CELLS: usize = 1_000_000;

impl Writer<'_> {
    /// Brings the option `map` of a `host` param to the state of `obj`.
    pub(super) fn sync_host(&self, map: &LoroMap, obj: &Map<String, Value>) -> Res {
        let stale: Vec<String> = map.keys().map(|k| k.to_string()).filter(|k| !obj.contains_key(k)).collect();
        for key in stale {
            map.delete(&key).context(LoroSnafu)?;
        }
        for (key, value) in obj {
            match value {
                Value::Object(o) => self.sync_map(&map_at(map, key)?, o, Ctx::Opaque)?,
                v => set_value(map, key, json_to_loro(v))?,
            }
        }
        Ok(())
    }
}

/// The list at `key` of `map`, if it is one.
fn movable(map: &LoroMap, key: &str) -> Option<LoroMovableList> {
    match map.get(key) {
        Some(ValueOrContainer::Container(Container::MovableList(l))) => Some(l),
        _ => None,
    }
}

/// A readable format-8 row: a string `id` and a `cells` map.
fn row_parts(entry: Option<ValueOrContainer>) -> Option<(String, LoroMap)> {
    let Some(ValueOrContainer::Container(Container::Map(m))) = entry else { return None };
    let id = match m.get("id") {
        Some(ValueOrContainer::Value(LoroValue::String(s))) => s.to_string(),
        _ => return None,
    };
    match m.get(CELLS) {
        Some(ValueOrContainer::Container(Container::Map(cells))) => Some((id, cells)),
        _ => None,
    }
}

/// A cell: a scalar; a container, a compound value or a missing one reads `null`.
fn cell(cells: &LoroMap, column: Option<&str>, depth: u32) -> Value {
    match column.and_then(|c| cells.get(c)) {
        Some(ValueOrContainer::Value(
            v
            @ (LoroValue::Null | LoroValue::Bool(_) | LoroValue::I64(_) | LoroValue::Double(_) | LoroValue::String(_)),
        )) => loro_to_json_at(&v, depth),
        _ => Value::Null,
    }
}

/// Ids made valid and unique, the first occurrence keeping its own ([`IdRepair`]).
fn repair(ids: &[Option<String>]) -> Vec<String> {
    let mut repair = IdRepair::new();
    ids.iter().map(|id| repair.repair_id(id.as_deref().unwrap_or_default())).collect()
}

/// Whether the opaque read of the `dataset` `map`, at `depth`, would lose part of it: a list or
/// other container it cannot read (v12 peers can mix `{columns, rows}` with other keys), or a
/// non-empty map past [`MAX_DEPTH`].
pub(super) fn opaque_read_loses(map: &LoroMap, depth: u32) -> bool {
    if depth >= MAX_DEPTH {
        return !map.is_empty();
    }
    map.keys().any(|k| {
        matches!(map.get(&k), Some(ValueOrContainer::Container(c)) if !matches!(c, Container::Map(_) | Container::Text(_)))
    })
}

/// Reads the `{columns, rows}` map app v12 (format 8) stored as a `dataset`, at `depth`, into
/// `{columns, ids, source}`; `None` if `map` is not one.
///
/// As v12 read it: a duplicate column is dropped (cells are keyed by column id), as is a row
/// recreated twice (same id, same cells); a row without an id or cells is reported; ids are
/// repaired; the size is bounded and a cut reported.
pub(super) fn read_dataset(map: &LoroMap, depth: u32, issues: &mut Vec<Issue>) -> Option<Value> {
    if depth >= MAX_DEPTH || map.len() != 2 {
        return None;
    }
    let (columns, rows) = (movable(map, COLUMNS)?, movable(map, ROWS)?);
    let mut seen_columns: HashSet<String> = HashSet::new();
    let raw_columns: Vec<Option<String>> = (0..columns.len().min(MAX_COLUMNS))
        .map(|j| match columns.get(j) {
            Some(ValueOrContainer::Value(LoroValue::String(s))) => Some(s.to_string()),
            _ => None,
        })
        .filter(|c| c.as_ref().is_none_or(|c| seen_columns.insert(c.clone())))
        .collect();
    let max_rows = (MAX_CELLS / raw_columns.len().max(1)).clamp(1, MAX_ROWS);
    if columns.len() > MAX_COLUMNS || rows.len() > max_rows {
        issues.push(truncated(DATASET));
    }
    let mut ids = Vec::new();
    let mut source: Vec<Value> = Vec::new();
    // Rows kept, by raw id and serialized cells: linear in the cells, even for thousands of
    // rows under one id.
    let mut kept: HashSet<(String, String)> = HashSet::new();
    for i in 0..rows.len().min(max_rows) {
        let Some((id, cells)) = row_parts(rows.get(i)) else {
            issues.push(data_issue(Message::new("issue-unreadable-row")));
            continue;
        };
        let row = Value::Array(raw_columns.iter().map(|c| cell(&cells, c.as_deref(), depth + 3)).collect());
        if !kept.insert((id.clone(), row.to_string())) {
            continue;
        }
        source.push(row);
        ids.push(Some(id));
    }
    let mut out = Map::new();
    out.insert(COLUMNS.into(), Value::from(repair(&raw_columns)));
    out.insert("ids".into(), Value::from(repair(&ids)));
    out.insert("source".into(), Value::Array(source));
    Some(Value::Object(out))
}
