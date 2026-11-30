//! Commits a compaction: a data's overlay folded into a new base, in a new `layer` epoch.

use std::sync::Arc;

use oku_slides_data::{BaseRef, DataId, Table};

use super::{DeckReplica, KnowledgeSync};
use crate::error::ReplicaError;

impl DeckReplica {
    /// Replaces data `id`'s layer with epoch `epoch` over `base`, its overlay emptied, without
    /// an undo step. `from` is the table the base was written from.
    ///
    /// Returns `false`, writing nothing, when the data is gone or its table is no longer
    /// `from` (an edit landed while the base was written): the base would miss it. A
    /// truncated data compacts too: its read prefix becomes the data.
    ///
    /// # Errors
    ///
    /// Those of [`Self::apply_silent`].
    ///
    /// Its commits carry [`super::compact::COMPACT_DATA`]: a compaction is no edit.
    pub fn compact_data(
        &mut self,
        id: &DataId,
        from: &Table,
        epoch: String,
        base: BaseRef,
    ) -> Result<bool, ReplicaError> {
        let (mut deck, _) = self.deck();
        let Some(data) = deck.data.get_mut(id) else { return Ok(false) };
        // A query data has no table to compact.
        if data.table() != Some(from) {
            return Ok(false);
        }
        let Some(table) = Arc::make_mut(data).table_mut() else { return Ok(false) };
        table.epoch = epoch;
        table.base = Some(base);
        table.cells.clear();
        // A truncated data is never written back; its compaction is the exception, as the
        // new layer holds the prefix read, now within the bounds.
        deck.truncated.remove(id);
        // The deck was read from this replica: its knowledge bundle is the replica's own, so
        // the root is left alone. Dropping the bundle spares reconcile_doc copying and
        // serializing up to 16 MiB that Unchanged then ignores.
        deck.knowledge.clear();
        self.apply_marked(&deck, KnowledgeSync::Unchanged, Some(super::compact::COMPACT_DATA), false)?;
        Ok(true)
    }
}

#[cfg(test)]
#[path = "compact_data_tests.rs"]
mod compact_data_tests;
