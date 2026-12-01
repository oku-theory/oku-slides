//! The views of a deck tab ([`DeckView`]): tabs holding no session, each over its owner deck tab.
//!
//! At most one of each kind per deck tab, titled as it, never dirty; each opens where its kind
//! places it ([`DeckView::placement`]). It closes with its owner, in any window; restored only
//! after its owner, when that is a restored deck tab.

use std::collections::HashSet;
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};

use snafu::{OptionExt, ensure};

use crate::agent::bounds::label;
use crate::agent::{TabOpen, WorkspaceRefusal};
use crate::error::{Result, UnknownTabSnafu, WrongDocumentSnafu};
use crate::tab_document::DeckView;
use crate::{DocumentKind, Request, TabDocument, TabInfo};

use super::{Slot, Tab, TabPlace, Workspace, number, relock};

/// Where a new view of a deck tab opens.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Placement {
    /// After its owner, in the owner's window.
    AfterOwner,
    /// Alone in a new window, which gets the focus.
    NewWindow,
}

impl DeckView {
    /// Where a new view of this kind opens.
    #[must_use]
    pub(crate) fn placement(self) -> Placement {
        match self {
            Self::Knowledge => Placement::AfterOwner,
            Self::DataCanvas => Placement::NewWindow,
        }
    }
}

/// The info of deck tab `owner`'s view `kind`: the owner's title, nothing else of it.
fn view_info(kind: DeckView, owner: &str, title: String) -> TabInfo {
    TabInfo {
        title,
        dirty: false,
        dirty_revision: None,
        pristine: false,
        theme: None,
        document: kind.document(owner),
        created: None,
        knowledge: None,
        data: None,
    }
}

impl Workspace {
    /// Opens deck tab `owner`'s view `kind` where its kind places it, or the one it has; activated when `activate`.
    ///
    /// Not activated, a new tab still is in a window without a valid active tab. Returns the
    /// view's tab and whether it is new.
    ///
    /// # Errors
    ///
    /// `UnknownTab` for an unknown owner (or once settled), `WrongDocument` for one that is not a deck tab.
    ///
    /// # Blocking
    ///
    /// Runs under the caller's workspace guard; reads no session.
    pub(crate) fn open_view(&mut self, owner: &str, kind: DeckView, activate: bool) -> Result<(String, bool)> {
        // As a closed tab: once settled, nothing opens.
        ensure!(!self.is_closed(), UnknownTabSnafu { id: owner });
        let title = self.ensure_deck_owner(owner)?;
        if let Some(id) = self.view_tab_of(owner, kind) {
            if activate {
                self.activate(&id)?;
                self.save_layout();
            }
            return Ok((id, false));
        }
        let id = self.next_tab_id();
        let tab = Tab::view(kind, view_info(kind, owner, title));
        match kind.placement() {
            Placement::AfterOwner => {
                let window = self.tab_window(owner).context(UnknownTabSnafu { id: owner })?.to_owned();
                self.insert_tab_with(Some(&window), id.clone(), tab, &TabPlace::After(owner.to_owned()), activate);
            }
            // Its own window is focused: `activate` only matters beside other tabs.
            Placement::NewWindow => self.insert_tab_with(None, id.clone(), tab, &TabPlace::End, activate),
        }
        self.save_layout();
        Ok((id, true))
    }

    /// Detaches and removes deck tab `owner`'s views, once the owner is out.
    ///
    /// A detach failure is logged: the owner is gone, so it must not stop half-way.
    pub(super) fn remove_views_of(&mut self, owner: &str) -> Vec<(String, Tab)> {
        let mut gone = Vec::new();
        for t in self.views_of(owner) {
            if let Err(e) = self.detach(&t) {
                tracing::warn!(tab = %t, error = %e.one_line(), "deck tab view not detached");
            }
            gone.extend(self.remove_tab(&t));
        }
        gone
    }

    /// The `(owner, canvas)` of each data canvas among `closing` whose owner deck tab stays.
    pub(super) fn canvases_closing_alone(&self, closing: &[String]) -> Vec<(String, String)> {
        let owner = |id: &String| match self.tabs.get(id)?.info.document.deck_view()? {
            (DeckView::DataCanvas, owner) => Some(owner.to_owned()),
            (DeckView::Knowledge, _) => None,
        };
        closing.iter().filter_map(|id| owner(id).filter(|o| !closing.contains(o)).map(|o| (o, id.clone()))).collect()
    }

    /// Clears each owner's agent-context selection from its closed data canvas, `(owner, canvas)`.
    ///
    /// As `record_usage`, lock released: the workspace lock to find the session, then the session
    /// alone. A dormant owner holds none (its rebuild starts without); an owner gone meanwhile
    /// is skipped.
    pub(super) fn clear_canvas_selections(ws: &Mutex<Self>, closed: &[(String, String)]) {
        for (owner, canvas) in closed {
            let (session, settled) = {
                let w = Self::lock(ws);
                let Ok(session) = w.session(owner) else { continue };
                (session, Arc::clone(&w.closed))
            };
            let mut slot = relock(&session);
            // As `acquire`: once `settle` ran, no session changes again.
            if settled.load(Ordering::SeqCst) {
                return;
            }
            if let Slot::Ready(s) = &mut *slot {
                s.clear_canvas_selection(canvas);
            }
        }
    }

    /// Deck tab `owner`'s selection request `req` from data canvas `canvas`, through
    /// [`Workspace::with_session`]; `true`: redraw the tab bar.
    ///
    /// Refused (`UnknownTab`) unless `canvas` is `owner`'s open data canvas, checked under the
    /// workspace lock before the session takes the selection and again after: a canvas closing
    /// in between may have cleared its selection before this one landed, so it is cleared here.
    /// A late selection never outlives its canvas.
    pub(super) fn canvas_select(ws: &Mutex<Self>, owner: &str, canvas: &str, req: Request) -> (Result<String>, bool) {
        let open = Self::lock(ws).ensure_canvas_of(owner, canvas);
        if let Err(e) = open {
            return (Err(e), false);
        }
        let (reply, changed) = Self::with_session(ws, owner, |s| s.handle(req));
        let reply = reply.and_then(|r| r);
        let still_open = Self::lock(ws).ensure_canvas_of(owner, canvas);
        match (reply, still_open) {
            (Ok(_), Err(gone)) => {
                if let Err(e) = Self::with_quiet(ws, owner, |s| s.clear_canvas_selection(canvas)).0 {
                    tracing::warn!(tab = %owner, error = %e.one_line(), "closed canvas selection not cleared");
                }
                (Err(gone), changed)
            }
            (reply, _) => (reply, changed),
        }
    }

    /// The view `kind` of deck tab `owner`, if open.
    #[must_use]
    pub(crate) fn view_tab_of(&self, owner: &str, kind: DeckView) -> Option<String> {
        self.tabs.iter().find(|(_, t)| t.info.document.deck_view() == Some((kind, owner))).map(|(id, _)| id.clone())
    }

    /// Every open view of deck tab `owner`, in tab id order.
    pub(super) fn views_of(&self, owner: &str) -> Vec<String> {
        let mut views: Vec<String> = self
            .tabs
            .iter()
            .filter(|(_, t)| t.info.document.deck_view().is_some_and(|(_, o)| o == owner))
            .map(|(id, _)| id.clone())
            .collect();
        views.sort_by_key(|id| number(id));
        views
    }

    /// Opens, or focuses, `tab`'s knowledge tab for its agent: `Opened` or `Focused`, never else.
    ///
    /// Either is shown only if `tab` is its window's active tab under the guard that opens it
    /// (t-1191). No gate asks first: a read-only view holds no work to protect.
    ///
    /// # Errors
    ///
    /// `UnknownTab`, `Closing`; `WrongDocument` (the session's) outside a deck tab.
    ///
    /// # Blocking
    ///
    /// Takes the workspace lock once.
    pub fn agent_open_knowledge(ws: &Mutex<Self>, tab: &str) -> Result<TabOpen, WorkspaceRefusal> {
        let mut w = Self::lock(ws);
        w.agent_window(tab)?;
        let shown = w.tab_shown(tab);
        let (id, new) = w.open_view(tab, DeckView::Knowledge, shown).map_err(|e| w.agent_refusal(e))?;
        Ok(if new { TabOpen::Opened { tab: id, shown } } else { TabOpen::Focused { tab: id, shown } })
    }

    /// Mirrors deck tab `owner`'s new `title` onto its views; `true` if one changed.
    pub(super) fn mirror_title(&mut self, owner: &str, title: &str) -> bool {
        let mut changed = false;
        for id in self.views_of(owner) {
            if let Some(t) = self.tabs.get_mut(&id)
                && t.info.title != title
            {
                title.clone_into(&mut t.info.title);
                changed = true;
            }
        }
        changed
    }

    /// Restores the view entries `(id, kind, owner)` whose owner is a restored deck tab without that view yet.
    ///
    /// Each other entry is dropped (logged): it holds nothing to keep, and a window left with no
    /// restored tab is not restored. So is one whose id another tab already holds, which it would replace.
    pub(super) fn restore_views(&mut self, entries: Vec<(String, DeckView, String)>, restored: &mut HashSet<String>) {
        for (id, kind, owner) in entries {
            let title = self
                .tabs
                .get(&owner)
                .filter(|t| restored.contains(&owner) && matches!(t.info.document, TabDocument::Deck { .. }))
                .map(|t| t.info.title.clone());
            match title {
                Some(title) if self.view_tab_of(&owner, kind).is_none() && !self.tabs.contains_key(&id) => {
                    self.tabs.insert(id.clone(), Tab::view(kind, view_info(kind, &owner, title)));
                    restored.insert(id);
                }
                _ => {
                    tracing::warn!(tab = %id, ?kind, owner = %label(&owner), "deck tab view dropped at resume: no owner deck, a duplicate, or its id taken");
                }
            }
        }
    }

    /// Refuses a `canvas` that is not deck tab `owner`'s open data canvas (`UnknownTab`).
    ///
    /// A selection names its canvas: one closed, or any other tab, names no canvas of `owner`.
    pub(super) fn ensure_canvas_of(&self, owner: &str, canvas: &str) -> Result<()> {
        let of_owner =
            self.tabs.get(canvas).and_then(|t| t.info.document.deck_view()) == Some((DeckView::DataCanvas, owner));
        ensure!(of_owner, UnknownTabSnafu { id: canvas });
        Ok(())
    }

    /// Refuses an owner that is not a deck tab (`UnknownTab`, `WrongDocument`); its title.
    fn ensure_deck_owner(&self, owner: &str) -> Result<String> {
        let t = self.tabs.get(owner).context(UnknownTabSnafu { id: owner })?;
        let kind = t.info.document.kind();
        ensure!(kind == DocumentKind::Deck, WrongDocumentSnafu { kind });
        Ok(t.info.title.clone())
    }
}

#[cfg(test)]
#[path = "workspace_deck_views_tests.rs"]
mod workspace_deck_views_tests;
