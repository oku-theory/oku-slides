//! Historique du deck : ses versions dans l'ordre, la lecture d'une
//! version, et la comparaison d'une version avec le deck courant.
//!
//! L'ordre est un tri topologique des *changes* (Lamport, puis pair) : tout
//! préfixe est une coupe causale. Un cran montre l'état après **tous** les
//! changes du préfixe, branches concurrentes comprises.
//!
//! One step per edit, not per change: an edit that adds slides or elements
//! commits its nodes born marked first (t-776), with the message
//! `oku-part:<label>`. Such intermediate commits have no step; the edit's final
//! commit contains them. `mov`s, of lists or of the deck tree, add no commit
//! (t-893). The compaction commits (t-770, and a data's, t-1802) have no step.
//!
//! Une version se lit par rejeu de ses opérations, jamais par `checkout` (t-809).

use std::cell::Cell;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::mem::ManuallyDrop;
use std::ops::ControlFlow;
use std::panic::{AssertUnwindSafe, catch_unwind};

use loro::{ExportMode, Frontiers, ID, LoroDoc, VersionVector};
use snafu::{OptionExt, ResultExt};

use super::schema::TAGS;
use super::{DeckRead, DeckReplica, PART, authors, check_trees, configure, read_deck, tags};
use crate::error::{ExportSnafu, ImportPanickedSnafu, ImportSnafu, NotADeckSnafu, ReplicaError, ReplicaInner};
use crate::model::Deck;
use crate::tag::TagFrontier;

/// Une version : l'état juste après une édition (son dernier commit).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Version {
    /// Name recorded by the author of the edit; `None` if they gave none.
    pub author: Option<String>,
    /// Secondes Unix (horloge de la machine de l'auteur : affichée, jamais triée).
    pub timestamp: i64,
    /// Libellé de l'édition (« Dictée : … ») ; `None` pour la création.
    pub label: Option<String>,
    /// Première version de ce pair dans l'ordre : début d'une session d'édition.
    pub session_start: bool,
    /// Édition dont un commit réunit des branches concurrentes (après une fusion).
    pub merge: bool,
    /// Names of the tags whose frontier is this version's cut, in tag id order.
    pub tags: Vec<String>,
}

/// Les versions d'un deck, et une copie du document pour les lire.
pub struct HistoryPreview {
    /// Copie détachée ; jamais libérée si une lecture a paniqué (verrous empoisonnés).
    doc: Option<LoroDoc>,
    poisoned: Cell<bool>,
    versions: Vec<Version>,
    cuts: Vec<Frontiers>,
}

impl std::fmt::Debug for HistoryPreview {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("HistoryPreview").field("versions", &self.versions.len()).finish_non_exhaustive()
    }
}

impl Drop for HistoryPreview {
    fn drop(&mut self) {
        // Libérer un document empoisonné par une panique ferait tomber l'app :
        // on le laisse fuir, comme `guarded` le fait à l'import.
        if self.poisoned.get()
            && let Some(doc) = self.doc.take()
        {
            std::mem::forget(doc);
        }
    }
}

pub(super) fn build(doc: &LoroDoc) -> HistoryPreview {
    let heads: Vec<ID> = doc.oplog_frontiers().iter().collect();
    let mut metas = Vec::new();
    // Un historique cohérent ne fait pas échouer le parcours ; en cas d'erreur,
    // la liste est simplement plus courte.
    let _ = doc.travel_change_ancestors(&heads, &mut |m| {
        metas.push(m);
        ControlFlow::Continue(())
    });
    metas.sort_by_key(|m| (m.lamport, m.id.peer));
    let (mut vv, mut seen) = (VersionVector::default(), HashSet::new());
    let (mut versions, mut cuts) = (Vec::with_capacity(metas.len()), Vec::with_capacity(metas.len()));
    // Intermediate commits of an edit (nodes born marked, t-776), per peer:
    // they have no step, the final commit carries it.
    let mut parts: HashMap<u64, bool> = HashMap::new();
    let mut last_part = None;
    let tagged = tagged_cuts(doc);
    for m in metas {
        let len = i32::try_from(m.len).unwrap_or(i32::MAX);
        vv.extend_to_include_last_id(ID::new(m.id.peer, m.id.counter + len - 1));
        let message = m.message.as_deref().unwrap_or_default();
        if super::compact::is_housekeeping(message) {
            // No content change: a tag taken right after it marks the version shown.
            let names = tags_at(&doc.vv_to_frontiers(&vv), &tagged);
            match versions.last_mut() {
                Some(Version { tags, .. }) => tags.extend(names),
                // The creation commit comes first: a compaction before it is a broken history.
                None if !names.is_empty() => tracing::error!(?names, "tags before the first version are not shown"),
                None => {}
            }
            continue;
        }
        let merge = m.deps.len() > 1;
        if let Some(label) = message.strip_prefix(PART) {
            *parts.entry(m.id.peer).or_default() |= merge;
            last_part = Some((m.id.peer, m.timestamp, label.to_owned()));
            continue;
        }
        let merge = parts.remove(&m.id.peer).unwrap_or_default() || merge;
        let cut = doc.vv_to_frontiers(&vv);
        versions.push(Version {
            author: authors::author_of(doc, m.id.peer),
            timestamp: m.timestamp,
            label: Some(message.to_owned()).filter(|s| !s.is_empty()),
            session_start: seen.insert(m.id.peer),
            merge,
            tags: tags_at(&cut, &tagged),
        });
        cuts.push(cut);
    }
    // Une édition interrompue (réconciliation en échec) laisse des commits
    // intermédiaires sans commit final : un dernier cran les montre.
    if let (false, Some((peer, timestamp, label))) = (parts.is_empty(), last_part) {
        let cut = doc.vv_to_frontiers(&vv);
        versions.push(Version {
            author: authors::author_of(doc, peer),
            timestamp,
            label: Some(label).filter(|s| !s.is_empty()),
            session_start: seen.insert(peer),
            merge: parts.into_values().any(|m| m),
            tags: tags_at(&cut, &tagged),
        });
        cuts.push(cut);
    }
    let copy = doc.fork();
    configure(&copy);
    HistoryPreview { doc: Some(copy), poisoned: Cell::new(false), versions, cuts }
}

/// The deck's held tags, each as its frontier's sorted ids and its name, in tag id order.
fn tagged_cuts(doc: &LoroDoc) -> Vec<(Vec<ID>, String)> {
    let stored = tags::read(&doc.get_map(TAGS), &mut Vec::new());
    stored
        .into_values()
        .filter_map(|tag| {
            let mut ids: Vec<ID> = tags::held(doc, &tag.frontier)?.iter().collect();
            ids.sort_unstable();
            Some((ids, tag.name))
        })
        .collect()
}

/// The names of the tags in `tagged` whose frontier is `cut`, compared as sets, no replay.
fn tags_at(cut: &Frontiers, tagged: &[(Vec<ID>, String)]) -> Vec<String> {
    let mut ids: Vec<ID> = cut.iter().collect();
    ids.sort_unstable();
    tagged.iter().filter(|(at, _)| *at == ids).map(|(_, name)| name.clone()).collect()
}

impl HistoryPreview {
    /// The versions, from oldest to newest.
    #[must_use]
    pub fn versions(&self) -> &[Version] {
        &self.versions
    }

    /// Number of versions.
    #[must_use]
    pub fn len(&self) -> usize {
        self.versions.len()
    }

    /// Are there no versions (deck without history)?
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.versions.is_empty()
    }

    /// Tests seulement : l'aperçu se comporte comme après une panique de
    /// lecture (version illisible) ; toute lecture suivante échoue.
    #[cfg(any(test, feature = "test-support"))]
    #[doc(hidden)]
    pub fn poison_for_tests(&self) {
        self.poisoned.set(true);
    }

    pub(super) fn cut(&self, index: usize) -> Option<&Frontiers> {
        self.cuts.get(index.min(self.cuts.len().saturating_sub(1)))
    }

    /// The deck just after version `index` (clamped to the last one).
    ///
    /// The version is replayed into a fresh document from its
    /// operations (`updates_till`), checked as on opening, read and then
    /// released: never a `checkout` (t-809). A panic poisons the copy.
    ///
    /// # Errors
    ///
    /// Copy already poisoned, or unreadable or malformed version (`Corrupted`).
    pub fn deck_at(&self, index: usize) -> Result<DeckRead, ReplicaError> {
        let (Some(doc), Some(cut)) = (self.doc.as_ref(), self.cut(index)) else {
            return Ok((Deck::empty(), Vec::new()));
        };
        if self.poisoned.get() {
            return Err(ImportPanickedSnafu.build().into());
        }
        replay(doc, cut).map_err(|e| {
            if e.is_none() {
                self.poisoned.set(true);
            }
            e.map_or_else(|| ImportPanickedSnafu.build().into(), Into::into)
        })
    }
}

impl DeckReplica {
    /// The deck at `frontier`, a tag's version this copy holds whole.
    ///
    /// Replayed like [`HistoryPreview::deck_at`] into a fresh document (`updates_till`), never
    /// a `checkout` (t-809). Synchronous and as costly as the history up to `frontier`: call
    /// it off the async runtime, as all session work runs.
    ///
    /// # Errors
    ///
    /// A frontier this copy does not hold (`NotADeck`), an unreadable or malformed version
    /// (`Corrupted`), or a replay that panicked (`ImportPanicked`).
    pub fn deck_at_frontier(&self, frontier: &TagFrontier) -> Result<DeckRead, ReplicaError> {
        let version = tags::held(&self.doc, frontier).context(NotADeckSnafu { what: "unknown tag version" })?;
        replay(&self.doc, &version).map_err(|e| e.map_or_else(|| ImportPanickedSnafu.build().into(), Into::into))
    }
}

/// `doc` replayed up to `version` into a fresh document, checked as on opening, read, then
/// released. `Err(None)`: the replay panicked, and the fresh document is leaked.
fn replay(doc: &LoroDoc, version: &Frontiers) -> Result<DeckRead, Option<ReplicaInner>> {
    let copy = ManuallyDrop::new(LoroDoc::new());
    configure(&copy);
    let read = catch_unwind(AssertUnwindSafe(|| -> Result<DeckRead, ReplicaInner> {
        let vv = doc.frontiers_to_vv(version).context(NotADeckSnafu { what: "unknown version" })?;
        let updates = doc.export(ExportMode::updates_till(&vv)).context(ExportSnafu)?;
        copy.import(&updates).context(ImportSnafu)?;
        check_trees(&copy)?;
        read_deck(&copy)
    }));
    let read = read.map_err(|_| None)?;
    // A version accepted, or refused before being read, is released without recursion.
    drop(ManuallyDrop::into_inner(copy));
    read.map_err(Some)
}

/// Les slides de `version` comparées à celles de `current`, par `id`.
#[must_use]
pub fn slide_changes(version: &Deck, current: &Deck) -> SlideChanges {
    let now: BTreeMap<&str, _> = current.slides.iter().map(|s| (s.id.as_str(), s)).collect();
    let then: BTreeMap<&str, _> = version.slides.iter().map(|s| (s.id.as_str(), s)).collect();
    SlideChanges {
        added_since: current
            .slides
            .iter()
            .filter(|s| !then.contains_key(s.id.as_str()))
            .map(|s| s.id.clone())
            .collect(),
        removed_since: version
            .slides
            .iter()
            .filter(|s| !now.contains_key(s.id.as_str()))
            .map(|s| s.id.clone())
            .collect(),
        changed_since: version
            .slides
            .iter()
            .filter(|s| now.get(s.id.as_str()).is_some_and(|c| *c != *s))
            .map(|s| s.id.clone())
            .collect(),
    }
}

/// Ce qui distingue une version du deck courant, slide par slide.
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize)]
pub struct SlideChanges {
    /// Slides du deck courant absentes de la version.
    pub added_since: Vec<String>,
    /// Slides de la version absentes du deck courant.
    pub removed_since: Vec<String>,
    /// Slides présentes des deux côtés, mais différentes.
    pub changed_since: Vec<String>,
}

#[cfg(test)]
#[path = "history_tests.rs"]
mod history_tests;

#[cfg(test)]
mod send_test {
    use super::HistoryPreview;

    fn assert_send<T: Send>() {}

    #[test]
    fn history_preview_is_send() {
        assert_send::<HistoryPreview>();
    }
}
