//! The deck as the interface reads it: each bound list view filled with its items.
//!
//! A flat `list` param holds a binding to deck data ([`oku_slides_core::ListBinding`]); fields,
//! item boxes, list handles and the element panel read its items. The session resolves them
//! itself at each read (`resolve_lists`), over the query results and the base cells the last
//! renders read ([`ListCache`](crate::list_cache::ListCache)), so a read never waits for a
//! render and never shows an older value: a list whose base cells are not cached yet is pending,
//! its items absent with `issue-list-pending` (a snapshot warning), offered for no edit. The
//! filled deck is read-only: writes stay ops on the real deck, an `edit_list` that core turns
//! into an `edit_data`.

use std::borrow::Cow;
use std::collections::BTreeSet;

use oku_slides_core::{Deck, Issue, ResolvedList, ViewKey, ViewKind, fill_lists, plan_views};
use oku_slides_render::{resolve_lists, with_results};

use crate::Session;

/// The deck with its bound lists filled, and what reading them raised.
pub(crate) struct ListRead<'a> {
    /// The deck, each bound list replaced by its items (removed when empty or pending).
    pub(crate) deck: Cow<'a, Deck>,
    /// The lists' issues: pending bases, invalid cells, rows cut.
    pub(crate) issues: Vec<Issue>,
    /// The list views over a query data: read-only, like the query grid.
    pub(crate) derived: BTreeSet<ViewKey>,
    /// The list views whose base cells are not read yet: no items, nothing to edit.
    pub(crate) pending: BTreeSet<ViewKey>,
}

impl ListRead<'_> {
    /// Whether the list `param` of `element` on `slide` is a view over a query data.
    pub(crate) fn is_derived(&self, slide: &str, element: &str, param: &str) -> bool {
        holds(&self.derived, slide, element, param)
    }

    /// Whether the list `param` of `element` on `slide` waits for its base cells.
    pub(crate) fn is_pending(&self, slide: &str, element: &str, param: &str) -> bool {
        holds(&self.pending, slide, element, param)
    }

    /// Whether the list `param` of `element` on `slide` offers no item to edit: over a query
    /// data or pending. Fields, item boxes and list handles leave such a list out.
    pub(crate) fn is_fixed(&self, slide: &str, element: &str, param: &str) -> bool {
        self.is_derived(slide, element, param) || self.is_pending(slide, element, param)
    }
}

/// Whether `keys` holds the list `param` of `element` on `slide`.
fn holds(keys: &BTreeSet<ViewKey>, slide: &str, element: &str, param: &str) -> bool {
    keys.iter().any(|k| k.slide == slide && k.element == element && k.param == param)
}

impl Session {
    /// The deck with its bound lists read into items ([`ListRead`]).
    pub(crate) fn list_read(&self) -> ListRead<'_> {
        let deck = self.doc.sources.deck();
        let results = self.query_results(deck);
        let over = with_results(deck, &results);
        let (plans, _) = plan_views(&over, &self.registry);
        let assets = &self.doc.sources.assets;
        let (lists, issues) = resolve_lists(&over, &self.registry, &plans, Some(&self.list_cache), &results, &|id| {
            assets.contains_key(id)
        });
        let derived = plans
            .iter()
            .filter(|p| p.kind == ViewKind::List && deck.data.get(p.data.as_str()).is_some_and(|d| d.sql().is_some()))
            .map(|p| ViewKey::of(&p.view))
            .collect();
        let pending =
            lists.iter().filter(|(_, l)| matches!(l, ResolvedList::Pending)).map(|(k, _)| k.clone()).collect();
        ListRead { deck: fill_lists(deck, &lists), issues, derived, pending }
    }

    /// The issues reading the deck's lists raises: a list over a base no render read yet
    /// (`issue-list-pending`), a cell its field refuses, rows past the list's bound, a flat list
    /// still holding inline items (`issue-list-inline-kept`). The snapshot shows them among its
    /// warnings.
    pub(crate) fn list_issues(&self) -> Vec<Issue> {
        let mut issues = self.list_read().issues;
        issues.extend(crate::charts::inline_lists(self.doc.sources.deck(), &self.registry));
        issues
    }
}

#[cfg(test)]
#[path = "list_read_tests.rs"]
mod list_read_tests;
