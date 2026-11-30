//! The base cells the render worker read for list views, kept by base id.
//!
//! Only the worker opens base files; each render hands back the base cells its list views read
//! (`RemoteCompiled::base_cells`). The session keeps them here and reads its bound lists over
//! them ([`BaseRead`]) without waiting for a render. A base is content-addressed, so a cell kept
//! is never stale; a cell the cache lacks (a list over a base no render read yet) is a read
//! error, which makes that list pending (`issue-list-pending`), never empty or older.

use std::collections::BTreeMap;
use std::ops::Range;

use oku_slides_data::{CellKey, CellRead, DataCell, DataError, Dataset, Table};
use oku_slides_render::{BaseCells, BaseRead};

/// The base cells list views read, by base id (hexadecimal), then by row and column id.
#[derive(Debug, Default)]
pub(crate) struct ListCache {
    bases: BTreeMap<String, BTreeMap<CellKey, DataCell>>,
}

impl ListCache {
    /// Keeps the cells of `read`, beside those already kept.
    pub(crate) fn absorb(&mut self, read: &[BaseCells]) {
        for base in read {
            let cells = self.bases.entry(base.base.clone()).or_default();
            cells.extend(base.cells.iter().map(|(k, v)| (k.clone(), v.clone())));
        }
    }

    /// The kept cell of `base` (hexadecimal id) at `row` and data column `data_column`.
    pub(crate) fn cell(&self, base: &str, row: &str, data_column: &str) -> Option<&DataCell> {
        self.bases.get(base)?.get(&CellKey { row: row.to_owned(), column: data_column.to_owned() })
    }

    /// Forgets every cell: another deck is installed.
    pub(crate) fn clear(&mut self) {
        self.bases.clear();
    }
}

impl BaseRead for ListCache {
    fn read_view(
        &self,
        table: &Table,
        columns: &[String],
        rows: Range<usize>,
        max_cell_chars: usize,
    ) -> Result<Dataset, DataError> {
        let base = table.base.as_ref().ok_or_else(|| DataError::base_invalid("no base"))?;
        let hex = base.id.hex();
        let kept = self.bases.get(hex);
        let mut header = Vec::with_capacity(columns.len());
        for id in columns {
            let column = table.columns.iter().find(|c| c.id == *id).ok_or_else(|| DataError::no_column(id))?;
            header.push(DataCell::Text(column.name.clone()));
        }
        let mut source = vec![header];
        let mut ids = vec![String::new()];
        let end = rows.end.min(table.rows.len());
        for row in (rows.start.min(end)..end).filter_map(|i| table.rows.get(i)) {
            let mut cells = Vec::with_capacity(columns.len());
            for column in columns {
                let cell = match table.cell(row, column) {
                    CellRead::Overlay(cell) => cell.clone(),
                    CellRead::Cleared | CellRead::Null => DataCell::Null,
                    CellRead::Base => kept
                        .and_then(|k| k.get(&CellKey { row: row.to_owned(), column: column.clone() }))
                        .cloned()
                        .ok_or_else(|| {
                            DataError::base_invalid(format!("base {hex}: cell {row}/{column} not read yet"))
                        })?,
                };
                cells.push(cut(cell, max_cell_chars));
            }
            source.push(cells);
            ids.push(row.to_owned());
        }
        Ok(Dataset { source, ids, columns: columns.to_vec() })
    }
}

/// `cell`, its text cut to `max` characters.
fn cut(cell: DataCell, max: usize) -> DataCell {
    match cell {
        DataCell::Text(s) if s.chars().count() > max => DataCell::Text(s.chars().take(max).collect()),
        other => other,
    }
}

#[cfg(test)]
#[path = "list_cache_tests.rs"]
mod list_cache_tests;
