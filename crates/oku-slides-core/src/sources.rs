//! The sources zip (format `oku-slides-sources`, version 18): the deck's Loro
//! replica (`deck.loro`), the original assets, the fonts, the widget pack
//! versions (`widgets/<hex>/widgets.json`, `widgets/<hex>/widgets/<name>.typ`),
//! the layout versions (`layouts/<hex>/layouts.json`,
//! `layouts/<hex>/layouts/<name>.typ`) and the theme versions
//! (`themes/<hex>/theme.json`, see `sources_themes.rs`), the data bases
//! (`bases/<hex>.parquet`) and the query result cache (`data/<key hex>.json`, see
//! `sources_results.rs`). This blob is the one stored in the PDF.
//!
//! [`SourceBundle`] holds the replica; the [`Deck`] is only a view of it,
//! replaced by [`SourceBundle::apply`], [`SourceBundle::undo`] and
//! [`SourceBundle::redo`]. Invariant: the view always equals the replica's
//! read-back (`replica().deck().0 == *deck()`). The read-back is canonical, so
//! the view is too: [`SourceBundle::new`] canonicalizes the deck it receives
//! ([`canonicalize`](crate::canonicalize)), and `apply` expects an already
//! canonical deck (the one [`apply_all`](crate::apply_all) returns), which a
//! `debug_assert!` checks. A zip of an older version (1: `deck.json`; 2 to 17)
//! is no longer read.
//!
//! The bundle carries the widget registry its replica writes with; merge and
//! restore pass it to `validate`.

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use oku_slides_data::{BaseId, BaseRef, DataId, Table};
use sha2::{Digest, Sha256};
use snafu::{ResultExt, ensure};

use crate::error::{ReplicaSnafu, SourcesError, TooDeepSnafu};
use crate::knowledge::OkfBundle;
use crate::locate::MAX_SLOT_DEPTH;
use crate::model::Deck;
use crate::ops::Moved;
use crate::pack::{PackFiles, PackManifest, PackVersion};
use crate::pack_kind::PackKind;
use crate::replica::{DeckRead, DeckReplica, HistoryPreview, KnowledgeSync, ReplicaLimits};
use crate::sources_bases::BaseFiles;
use crate::sources_results::{CachedResult, ResultKeyHex};
use crate::usage::UsageLedger;
use crate::validate::{Issue, validate};
use crate::widget::WidgetRegistry;

#[path = "sources_packs.rs"]
mod packs;
#[path = "sources_themes.rs"]
mod themes;
#[path = "sources_zip.rs"]
mod zip_io;

use themes::theme_issues;

/// Value of the `format` field in a source zip's manifest.
pub const SOURCES_FORMAT: &str = "oku-slides-sources";
/// Version of the source format; follows each change of `REPLICA_FORMAT`.
pub const SOURCES_VERSION: u32 = 18;
/// Oldest source version read: 14, written by app v12 (replica format 8, ADR-0016).
pub(crate) const OLDEST_SOURCES_VERSION: u32 = 14;

/// Plafonds de lecture d'un zip de sources (octets non fiables).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SourceLimits {
    /// Taille maximale de `deck.loro` (réglage `[sources] max_replica_mib`).
    pub replica_bytes: usize,
    /// Taille décompressée maximale de tout ce qui est lu du zip : manifeste,
    /// `deck.loro`, assets, polices, packs, thèmes (réglage `[sources] max_sources_mib`).
    pub total_bytes: usize,
    /// Délai de compaction, en secondes (réglage `[sources] compact_after_days`) ; 0 : jamais.
    pub compact_after_secs: i64,
}

impl SourceLimits {
    /// Les limites d'ouverture du replica.
    #[must_use]
    pub fn replica(&self) -> ReplicaLimits {
        ReplicaLimits { max_bytes: self.replica_bytes, compact_after_secs: self.compact_after_secs }
    }
}

/// Last knowledge generation handed out, process-wide: two bundles never share one.
static LAST_GENERATION: AtomicU64 = AtomicU64::new(0);

/// A knowledge generation never handed out before in this process.
fn fresh_generation() -> u64 {
    LAST_GENERATION.fetch_add(1, Ordering::Relaxed) + 1
}

/// Identifiant d'un asset : `sha256:<hex>` de son contenu.
#[must_use]
pub fn asset_id(bytes: &[u8]) -> String {
    format!("sha256:{}", hex::encode(Sha256::digest(bytes)))
}

/// Le deck (vue du replica), ses assets et ses polices.
#[derive(Debug)]
pub struct SourceBundle {
    replica: DeckReplica,
    /// Vue matérialisée du replica, égale à sa relecture : jamais modifiée hors
    /// de `apply`, `apply_silent`, `undo`, `redo`, `restore`, `merge`.
    deck: Deck,
    /// Changes, to a value never seen before, whenever the view's knowledge bundle changes.
    knowledge_generation: u64,
    /// Changes, to a value never seen before, whenever the view is replaced.
    deck_generation: u64,
    /// An application that sent `Changed` failed: the doc's knowledge root may be partly
    /// written, so the next application sends `Changed` whatever its bundle.
    knowledge_unsynced: bool,
    /// Assets by id (`sha256:…`), add-only; shared: a clone takes no copy, an insert copies on write.
    pub assets: Arc<BTreeMap<String, Vec<u8>>>,
    /// Polices par nom de fichier, en ajout seul.
    pub fonts: BTreeMap<String, Vec<u8>>,
    /// Versions de packs de modèles par empreinte, en ajout seul : celle du
    /// deck et toutes celles que son historique a référencées.
    pub packs: BTreeMap<PackVersion, PackFiles>,
    /// Versions de thèmes par empreinte, en ajout seul : celle du deck et
    /// toutes celles que son historique a référencées.
    pub themes: BTreeMap<PackVersion, PackFiles>,
    /// Agent usage by turn, add-only (`usage.jsonl`); never part of the deck or the replica.
    pub usage: UsageLedger,
    /// The data bases this bundle received (its file's, its compactions', its pastes'), add-only;
    /// a data whose base is not among them reads as `issue-data-base-missing`.
    pub bases: BTreeSet<BaseId>,
    /// The query results the zip caches (`data/`), checked against its bases but not against the
    /// deck: the session keeps those its own keys name. A save writes these, the session first
    /// setting them to the ready results its queries and their reads at a tag need. Not part
    /// of equality: a cache.
    pub results: BTreeMap<ResultKeyHex, CachedResult>,
}

/// Two bundles are equal when they show the same deck, assets, fonts, packs, themes and usage.
///
/// The replica's history and the knowledge generation do not count.
impl PartialEq for SourceBundle {
    fn eq(&self, other: &Self) -> bool {
        self.deck == other.deck
            && self.assets == other.assets
            && self.fonts == other.fonts
            && self.packs == other.packs
            && self.themes == other.themes
            && self.usage == other.usage
            && self.bases == other.bases
    }
}

impl SourceBundle {
    /// A new bundle: new replica (new `deck_uid`), with no asset, font, pack or theme.
    ///
    /// Its usage ledger (`usage.jsonl`) starts empty too. The deck is first put in canonical form (which repairs duplicate
    /// ids: an exact copy is dropped), then its host parameters are
    /// normalized as by the ops (row and column ids
    /// set: a JSON deck also merges cell by cell), then it is
    /// put back in canonical form. Deduplication must precede
    /// normalization, which would set different random ids on each
    /// copy, and the read-back would no longer see an exact copy there. A deck where an element
    /// exceeds [`MAX_SLOT_DEPTH`] is refused: reading the replica back
    /// would stop it at that bound, and the view would differ.
    ///
    /// # Errors
    ///
    /// Element beyond [`MAX_SLOT_DEPTH`], or replica that refuses the deck.
    pub fn new(mut deck: Deck, registry: Arc<WidgetRegistry>) -> Result<Self, SourcesError> {
        let too_deep = deck.slides.iter().flat_map(|s| s.walk()).any(|l| l.depth >= MAX_SLOT_DEPTH);
        ensure!(!too_deep, TooDeepSnafu { max: MAX_SLOT_DEPTH });
        crate::canonicalize(&mut deck);
        crate::ops::normalize_hosts(&registry, &mut deck);
        crate::canonicalize(&mut deck);
        let replica = DeckReplica::new(&deck, registry).context(ReplicaSnafu)?;
        let (assets, fonts, packs, themes, usage, bases) = Default::default();
        let knowledge_generation = fresh_generation();
        let deck_generation = fresh_generation();
        let knowledge_unsynced = false;
        let results = BTreeMap::new();
        Ok(Self {
            replica,
            deck,
            knowledge_generation,
            deck_generation,
            knowledge_unsynced,
            assets,
            fonts,
            packs,
            themes,
            usage,
            bases,
            results,
        })
    }

    /// A bundle around a replica read back by [`DeckReplica::from_snapshot`].
    ///
    /// It takes the first read the replica gave (made under guard: it is not
    /// redone here). Also returns what that read could not read, and the deck's
    /// pack and theme versions when they are missing. The usage ledger starts
    /// empty; `read_zip` sets it.
    #[must_use]
    #[expect(clippy::too_many_arguments, reason = "the parts of one read bundle, each from its own file")]
    pub fn from_replica(
        replica: DeckReplica,
        (deck, mut issues): DeckRead,
        assets: BTreeMap<String, Vec<u8>>,
        fonts: BTreeMap<String, Vec<u8>>,
        packs: BTreeMap<PackVersion, PackFiles>,
        themes: BTreeMap<PackVersion, PackFiles>,
        bases: BTreeSet<BaseId>,
    ) -> (Self, Vec<Issue>) {
        let assets = Arc::new(assets);
        let bundle = Self {
            replica,
            deck,
            knowledge_generation: fresh_generation(),
            deck_generation: fresh_generation(),
            knowledge_unsynced: false,
            assets,
            fonts,
            packs,
            themes,
            usage: UsageLedger::default(),
            bases,
            results: BTreeMap::new(),
        };
        issues.extend(bundle.embedded_issues());
        (bundle, issues)
    }

    /// Chaque épinglage du deck (widgets et layouts) : version embarquée, de
    /// la sorte de sa carte, manifeste conforme, besoins épinglés parmi les
    /// packs de widgets. Une version absente n'est signalée qu'une fois, même
    /// épinglée sous deux espaces de noms. Un espace de noms épinglé sous les
    /// deux sortes (fusion, deck écrit à la main) est signalé : le rendu n'en
    /// garde qu'une.
    fn embedded_issues(&self) -> Vec<Issue> {
        let mut issues: Vec<Issue> = self
            .deck
            .widgets
            .keys()
            .filter(|ns| self.deck.layouts.contains_key(*ns))
            .map(Issue::pack_kind_conflict)
            .collect();
        let mut missing = HashSet::new();
        let maps = [(PackKind::Widgets, &self.deck.widgets), (PackKind::Layouts, &self.deck.layouts)];
        for (kind, pins) in maps {
            for (ns, pin) in pins {
                match self.packs.get(&pin.version) {
                    None => {
                        if missing.insert(&pin.version) {
                            issues.push(Issue::pack_version_missing(&pin.version));
                        }
                    }
                    Some(files) if files.kind() != kind => issues.push(Issue::pack_kind_mismatch(ns)),
                    Some(files) => match PackManifest::from_files(files) {
                        Ok(m) if m.id == pin.id && m.namespace == *ns && m.requires == pin.requires => {}
                        Err(e) => match e.token_entry() {
                            Some(entry) => issues.push(Issue::pack_tokens_invalid(ns, &entry.to_string())),
                            None => issues.push(Issue::pack_pin_mismatch(ns)),
                        },
                        Ok(_) => issues.push(Issue::pack_pin_mismatch(ns)),
                    },
                }
                for required in pin.requires.iter().filter(|r| !self.deck.widgets.contains_key(*r)) {
                    issues.push(Issue::pack_requirement_missing(ns, required));
                }
            }
        }
        issues.extend(theme_issues(&self.deck, &self.themes));
        let mut seen = HashSet::new();
        for data in self.deck.data.values() {
            if let Some(base) = data.table().and_then(|t| t.base.as_ref())
                && !self.bases.contains(&base.id)
                && seen.insert(&data.name)
            {
                issues.push(crate::validate_data::base_missing(&data.name));
            }
        }
        issues
    }

    /// Folds data `id` into `base` in a new layer `epoch`, without an undo step (see
    /// [`DeckReplica::compact_data`]); the base becomes known. `false`: nothing written.
    ///
    /// # Errors
    ///
    /// Those of [`DeckReplica::compact_data`].
    pub fn compact_data(
        &mut self,
        id: &DataId,
        from: &Table,
        epoch: String,
        base: BaseRef,
    ) -> Result<bool, SourcesError> {
        let known = base.id.clone();
        if !self.replica.compact_data(id, from, epoch, base).context(ReplicaSnafu)? {
            return Ok(false);
        }
        self.bases.insert(known);
        self.reread();
        self.debug_assert_view_matches_replica();
        Ok(true)
    }

    /// Ajoute une version de pack et renvoie son empreinte.
    pub fn add_pack(&mut self, files: PackFiles) -> PackVersion {
        add_versioned(&mut self.packs, files)
    }

    /// Ajoute une version de thème (`theme.json`, sans widget) et renvoie son empreinte.
    pub fn add_theme(&mut self, files: PackFiles) -> PackVersion {
        add_versioned(&mut self.themes, files)
    }

    /// The bases the deck reads now or its tags pin, among those the bundle knows: what its
    /// tab keeps from the base store's collection.
    #[must_use]
    pub fn kept_bases(&self) -> BTreeSet<BaseId> {
        let mut kept = self.deck.manual_bases();
        kept.extend(self.deck.pinned_bases());
        kept.retain(|id| self.bases.contains(id));
        kept
    }

    /// The deck, canonical view equal to the replica's read-back.
    #[must_use]
    pub fn deck(&self) -> &Deck {
        &self.deck
    }

    /// The deck's knowledge as an OKF bundle, citing images among the bundle's assets.
    ///
    /// # Errors
    /// As [`okf_bundle`](crate::knowledge::okf_bundle): a path that does not parse is a bug.
    pub fn okf_bundle(&self) -> Result<OkfBundle, SourcesError> {
        crate::knowledge::okf_bundle(&self.deck.knowledge, &self.assets)
    }

    /// The deck view's generation: equal values mean the same view, so what is derived from it
    /// (a hash per slide) is kept while it holds.
    ///
    /// Fresh, process-wide, at creation and every time the view is replaced (apply, undo,
    /// redo, restore, merge), even by an equal deck.
    #[must_use]
    pub fn deck_generation(&self) -> u64 {
        self.deck_generation
    }

    /// The knowledge bundle's generation: equal values mean an unchanged bundle.
    ///
    /// Fresh, process-wide, at creation and at every change of the bundle, whatever made it
    /// (apply, undo, redo, restore, merge); a slide edit keeps it.
    #[must_use]
    pub fn knowledge_generation(&self) -> u64 {
        self.knowledge_generation
    }

    /// The Loro replica, source of truth of the deck.
    #[must_use]
    pub fn replica(&self) -> &DeckReplica {
        &self.replica
    }

    /// Was the replica written in an older format ([`DeckReplica::needs_upgrade`])?
    #[must_use]
    pub fn needs_upgrade(&self) -> bool {
        self.replica.needs_upgrade()
    }

    /// Le registre des widgets du replica.
    #[must_use]
    pub fn registry(&self) -> &WidgetRegistry {
        self.replica.registry()
    }

    /// Remplace le registre des widgets (voir [`DeckReplica::set_registry`]).
    pub fn set_registry(&mut self, registry: Arc<WidgetRegistry>) {
        self.replica.set_registry(registry);
    }

    /// Nom de l'auteur de ce pair, inscrit dans `peers` à sa première édition.
    pub fn set_author(&mut self, name: Option<String>) {
        self.replica.set_author(name);
    }

    /// Replaces the deck with `deck`, in one undo step `label`.
    ///
    /// `deck` is canonical (see the module invariant). With `merge`, the application joins
    /// the top step with the same key (see `DeckReplica::apply`).
    ///
    /// # Errors
    ///
    /// Those of [`DeckReplica::apply`], or author registration refused.
    pub fn apply(&mut self, deck: Deck, label: &str, merge: Option<&str>) -> Result<(), SourcesError> {
        self.apply_moving(deck, label, merge, &[])
    }

    /// Like `apply`, keeping the node of the elements in `moves` (see
    /// [`DeckReplica::apply_moving`]).
    ///
    /// # Errors
    ///
    /// Those of [`Self::apply`].
    pub fn apply_moving(
        &mut self,
        mut deck: Deck,
        label: &str,
        merge: Option<&str>,
        moves: &[Moved],
    ) -> Result<(), SourcesError> {
        // Non atomique (voir `DeckReplica::apply`) : les changements déjà
        // faits restent dans le doc ; le prochain commit, ou le prochain
        // export (dont le snapshot de reprise), valide ceux en attente.
        // Avant la réconciliation : la première édition de ce pair inscrit
        // son auteur dans le même commit.
        self.replica.claim_author().context(ReplicaSnafu)?;
        let sync = self.knowledge_sync(&mut deck);
        let applied = self.replica.apply_moving(&deck, label, merge, moves, sync);
        self.after_apply(deck, sync, applied)
    }

    /// Replaces the deck with `deck` (canonical), without an undo step.
    ///
    /// # Errors
    ///
    /// Those of [`DeckReplica::apply_silent`].
    pub fn apply_silent(&mut self, mut deck: Deck) -> Result<(), SourcesError> {
        // Même non-atomicité que `apply`.
        let sync = self.knowledge_sync(&mut deck);
        let applied = self.replica.apply_silent(&deck, sync);
        self.after_apply(deck, sync, applied)
    }

    /// Applies `deck` (canonical, its inline data lifted: the session does it) in silent commits,
    /// the last one bringing an older replica to the current format (t-1878): lift commits
    /// (`oku-lift`, [`DeckReplica::apply_lifted`]) when `deck` differs from the view, which peers
    /// lifting the same stored deck never report as a lost edit (t-1852), else `oku-migrate`
    /// ones. No undo step, no History version, no author, and no change for tags. Nothing
    /// happens when the replica is current and `deck` is the view.
    ///
    /// # Errors
    ///
    /// Those of [`DeckReplica::apply_lifted`] and [`DeckReplica::migrate`].
    pub fn migrate(&mut self, mut deck: Deck) -> Result<(), SourcesError> {
        let lifted = deck != self.deck;
        if !lifted && !self.needs_upgrade() {
            return Ok(());
        }
        let sync = self.knowledge_sync(&mut deck);
        let applied = if lifted { self.replica.apply_lifted(&deck, sync) } else { self.replica.migrate(&deck, sync) };
        self.after_apply(deck, sync, applied)
    }

    /// Whether `deck`'s bundle differs from the view's, or a failed application left the
    /// doc's knowledge root unsynced; an unchanged one is taken out of `deck`, so the replica
    /// never serializes it, and [`Self::after_apply`] puts the view's equal bundle back.
    ///
    /// Comparing the whole bundle on every edit is deliberate: it is far cheaper than
    /// reconciling it with the replica. Sharing the bundle behind an `Arc`, so an unchanged one
    /// compares by pointer, is deferred.
    fn knowledge_sync(&self, deck: &mut Deck) -> KnowledgeSync {
        if !self.knowledge_unsynced && deck.knowledge == self.deck.knowledge {
            drop(std::mem::take(&mut deck.knowledge));
            KnowledgeSync::Unchanged
        } else {
            KnowledgeSync::Changed
        }
    }

    /// After an application: on success, the view becomes `deck` with its bundle put back,
    /// and a different bundle takes a fresh generation. A failure leaves the view as it was,
    /// and one that sent `Changed` forces `Changed` on the next application.
    fn after_apply(
        &mut self,
        mut deck: Deck,
        sync: KnowledgeSync,
        applied: Result<(), crate::ReplicaError>,
    ) -> Result<(), SourcesError> {
        self.knowledge_unsynced |= applied.is_err() && sync == KnowledgeSync::Changed;
        applied.context(ReplicaSnafu)?;
        match sync {
            KnowledgeSync::Unchanged => deck.knowledge = std::mem::take(&mut self.deck.knowledge),
            KnowledgeSync::Changed => {
                self.knowledge_unsynced = false;
                if deck.knowledge != self.deck.knowledge {
                    self.knowledge_generation = fresh_generation();
                }
            }
        }
        self.deck = deck;
        self.deck_generation = fresh_generation();
        self.debug_assert_view_matches_replica();
        Ok(())
    }

    /// Debug builds only: the view is the replica read back. A non-canonical deck passed to
    /// `apply` would make them differ.
    fn debug_assert_view_matches_replica(&self) {
        debug_assert!(
            self.replica.deck().0 == self.deck,
            "the deck view differs from the replica read back: non-canonical deck?"
        );
    }

    /// Ouvre un groupe d'annulation (voir [`DeckReplica::begin_group`]).
    pub fn begin_group(&mut self, label: &str) {
        self.replica.begin_group(label);
    }

    /// Ferme le groupe d'annulation ouvert.
    pub fn end_group(&mut self) {
        self.replica.end_group();
    }

    /// The open undo group's label (see [`DeckReplica::group`]).
    #[must_use]
    pub fn group(&self) -> Option<&str> {
        self.replica.group()
    }

    /// The open group's own step (see [`DeckReplica::group_step`]).
    #[must_use]
    pub fn group_step(&self) -> Option<u64> {
        self.replica.group_step()
    }

    /// Reopens an undo group (see [`DeckReplica::resume_group`]).
    pub fn resume_group(&mut self, label: &str, step: Option<u64>) {
        self.replica.resume_group(label, step);
    }

    /// Étapes d'annulation empilées (voir [`DeckReplica::undo_steps`]).
    #[must_use]
    pub fn undo_steps(&self) -> u64 {
        self.replica.undo_steps()
    }

    /// Oublie l'historique d'annulation (voir [`DeckReplica::clear_undo`]).
    pub fn clear_undo(&mut self) {
        self.replica.clear_undo();
    }

    /// Drops the undo steps touching data `id` (see [`DeckReplica::drop_data_undo`]).
    pub fn drop_data_undo(&mut self, id: &DataId) -> crate::replica::Dropped {
        self.replica.drop_data_undo(id)
    }

    /// Undoes the last step; `false` if there was none.
    ///
    /// # Errors
    ///
    /// Loro refuses to apply the undo.
    pub fn undo(&mut self) -> Result<bool, SourcesError> {
        let done = self.replica.undo().context(ReplicaSnafu)?;
        if done {
            self.reread();
        }
        Ok(done)
    }

    /// Redoes the last undone step; `false` if there was none.
    ///
    /// # Errors
    ///
    /// Loro refuses to apply the redo.
    pub fn redo(&mut self) -> Result<bool, SourcesError> {
        let done = self.replica.redo().context(ReplicaSnafu)?;
        if done {
            self.reread();
        }
        Ok(done)
    }

    /// Relit la vue après un annuler ou un rétablir. Les `Issue` sont écartées :
    /// elles ne peuvent venir que d'un état déjà relu (et signalé) au chargement.
    fn reread(&mut self) {
        let deck = self.replica.deck().0;
        self.set_view(deck);
    }

    /// Replaces the view with `deck`, read back from the replica; a bundle that differs from
    /// the previous view's takes a fresh generation.
    fn set_view(&mut self, deck: Deck) {
        if deck.knowledge != self.deck.knowledge {
            self.knowledge_generation = fresh_generation();
        }
        self.deck = deck;
        self.deck_generation = fresh_generation();
    }

    /// Nombre maximal d'étapes d'annulation conservées ; `0` vaut `1`.
    pub fn set_undo_limit(&mut self, steps: usize) {
        self.replica.set_undo_limit(steps);
    }

    /// Les versions du deck, lisibles sur une copie.
    #[must_use]
    pub fn history(&self) -> HistoryPreview {
        self.replica.history()
    }

    /// Brings the deck back to the version `read`, in a new commit.
    ///
    /// `read` is what [`HistoryPreview::deck_at`] gave, possibly lifted by the caller
    /// (an older version's inline data, t-1880). The commit is the undoable step
    /// `label`: the deck becomes exactly `read`'s deck, host data normalized.
    ///
    /// As on opening or merging, a partly read version is
    /// restored as it was read (the one the preview showed); `read`'s
    /// problems are returned. On failure, the replica and the view
    /// are intact, with nothing pending ([`DeckReplica::restore`]). The
    /// returned problems include those `validate` reports.
    ///
    /// # Errors
    ///
    /// Version that the replica refuses to write.
    pub fn restore(&mut self, (mut deck, issues): DeckRead, label: &str) -> Result<Vec<Issue>, SourcesError> {
        // As `new`, which the preview borrows: without ids, the dataset would be
        // stored opaque (coarse merge) and the view would differ.
        // No `canonicalize`: `deck_at` reads the replica back, which already repairs the ids.
        crate::ops::normalize_hosts(self.replica.registry(), &mut deck);
        self.replica.restore(&deck, label).context(ReplicaSnafu)?;
        self.set_view(deck);
        self.debug_assert_view_matches_replica();
        Ok(self.with_validation(issues))
    }

    /// Merges `other`: its history, then its assets, fonts, packs, themes and usage.
    ///
    /// The usage ledgers are united by turn.
    /// On equal names, ours are kept. The view is read back; its unreadable parts are
    /// returned, followed by what `validate` reports (the bundle's registry), then one
    /// `issue-data-edits-lost` per data whose edits the merge lost.
    ///
    /// # Errors
    ///
    /// Those of [`DeckReplica::merge`]: unrelated deck, or malformed changes.
    pub fn merge(&mut self, other: SourceBundle) -> Result<(crate::MergeReport, Vec<Issue>), SourcesError> {
        let report = self.replica.merge(&other.replica).context(ReplicaSnafu)?;
        // Only new assets copy a map that is still shared (a theme job holds it).
        let mut new = Arc::unwrap_or_clone(other.assets);
        new.retain(|id, _| !self.assets.contains_key(id));
        if !new.is_empty() {
            Arc::make_mut(&mut self.assets).append(&mut new);
        }
        for (name, bytes) in other.fonts {
            self.fonts.entry(name).or_insert(bytes);
        }
        for (version, files) in other.packs {
            self.packs.entry(version).or_insert(files);
        }
        for (version, files) in other.themes {
            self.themes.entry(version).or_insert(files);
        }
        let usage_issues = self.usage.union(other.usage);
        self.bases.extend(other.bases);
        let (deck, issues) = self.replica.deck();
        self.set_view(deck);
        let mut issues = self.with_validation(issues);
        issues.extend(report.lost.iter().map(|id| {
            let name = self.deck.data.get(id).map_or(id.as_str(), |d| d.name.as_str());
            crate::validate_data::edits_lost(name)
        }));
        issues.extend(usage_issues);
        Ok((report, issues))
    }

    /// `issues` (ce que la relecture n'a pas pu lire), puis ce que
    /// [`validate`] signale sur la vue avec le registre et les assets du
    /// bundle : un paramètre gardé par un `SetKind` concurrent, un asset
    /// manquant… ; enfin les versions de pack et de thème du deck, si elles manquent. Un
    /// problème déjà signalé ne l'est pas deux fois.
    fn with_validation(&self, mut issues: Vec<Issue>) -> Vec<Issue> {
        for issue in self.validation_issues() {
            if !issues.contains(&issue) {
                issues.push(issue);
            }
        }
        issues
    }

    /// What [`validate`] says of the current deck with this bundle's registry and assets, then
    /// its pack and theme versions' issues; each issue once.
    #[must_use]
    pub fn validation_issues(&self) -> Vec<Issue> {
        let mut issues: Vec<Issue> = Vec::new();
        let assets: HashSet<String> = self.assets.keys().cloned().collect();
        for issue in validate(&self.deck, self.registry(), Some(&assets)) {
            if !issues.contains(&issue) {
                issues.push(issue);
            }
        }
        for issue in self.embedded_issues() {
            if !issues.contains(&issue) {
                issues.push(issue);
            }
        }
        issues
    }

    /// Adds an asset and returns its id.
    ///
    /// An asset already there changes nothing: a shared map is not copied.
    pub fn add_asset(&mut self, bytes: Vec<u8>) -> String {
        let id = asset_id(&bytes);
        if !self.assets.contains_key(&id) {
            Arc::make_mut(&mut self.assets).insert(id.clone(), bytes);
        }
        id
    }

    /// The sources zip, the usage ledger included.
    ///
    /// # Errors
    ///
    /// Tree too deep to be reopened, or zip write refused.
    pub fn to_zip(&self) -> Result<Vec<u8>, SourcesError> {
        self.to_zip_with(true)
    }

    /// The sources zip; `usage: false` leaves `usage.jsonl` out (usage not stored in decks).
    ///
    /// # Errors
    ///
    /// Tree too deep to be reopened, or zip write refused.
    pub fn to_zip_with(&self, usage: bool) -> Result<Vec<u8>, SourcesError> {
        self.to_zip_bases(usage, None)
    }

    /// As [`Self::to_zip_with`], the bases the deck uses now copied from `bases`.
    ///
    /// # Errors
    ///
    /// Those of [`Self::to_zip_with`]; `Base` when a base cannot be read, or the deck has one and
    /// `bases` is `None`.
    pub fn to_zip_bases(&self, usage: bool, bases: Option<&dyn BaseFiles>) -> Result<Vec<u8>, SourcesError> {
        Ok(self.write_zip(usage, bases)?.0)
    }

    /// As [`Self::to_zip_bases`], with the bases the tags pin that the zip leaves out (logged):
    /// unknown to the bundle, unreadable, or past the deck's base budget.
    ///
    /// # Errors
    ///
    /// Those of [`Self::to_zip_bases`].
    pub fn to_zip_pinned(
        &self,
        usage: bool,
        bases: Option<&dyn BaseFiles>,
    ) -> Result<(Vec<u8>, BTreeSet<BaseId>), SourcesError> {
        Ok(self.write_zip(usage, bases)?)
    }

    /// Reads a source zip back. The bytes come from a file: untrusted;
    /// `deck.loro` is read only if it fits in `limits.replica_bytes`, and the
    /// whole uncompressed in `limits.total_bytes`. Also returns what the
    /// replica read-back could not read, and the pack and
    /// theme versions dropped (content that does not yield its digest) or missing.
    /// `usage.jsonl` is read last, under its own cap [`crate::USAGE_MAX_BYTES`]
    /// outside `limits.total_bytes`; a ledger that cannot be read is reported, never an error.
    ///
    /// # Errors
    ///
    /// Unreadable zip or of another version, `deck.loro` missing, entry too
    /// large, invalid name, or replica refused.
    pub fn from_zip(
        bytes: &[u8],
        limits: SourceLimits,
        registry: Arc<WidgetRegistry>,
    ) -> Result<(Self, Vec<Issue>), SourcesError> {
        Self::from_zip_bases(bytes, limits, registry, None)
    }

    /// As [`Self::from_zip`], each `bases/` entry streamed into `bases` (hash checked) and known;
    /// without a store they are skipped, unread and uncounted, and read as missing.
    ///
    /// # Errors
    ///
    /// Those of [`Self::from_zip`]; `TooLarge` for a base past the budget or
    /// [`MAX_BASE_BYTES`](oku_slides_data::limits::MAX_BASE_BYTES), `Base` when the store refuses it.
    pub fn from_zip_bases(
        bytes: &[u8],
        limits: SourceLimits,
        registry: Arc<WidgetRegistry>,
        bases: Option<&dyn BaseFiles>,
    ) -> Result<(Self, Vec<Issue>), SourcesError> {
        Ok(Self::read_zip(bytes, limits, registry, bases)?)
    }
}

/// Range `files` sous son empreinte (sans écraser) et la renvoie.
fn add_versioned(map: &mut BTreeMap<PackVersion, PackFiles>, files: PackFiles) -> PackVersion {
    let version = files.version();
    map.entry(version.clone()).or_insert(files);
    version
}

#[cfg(test)]
#[path = "sources_tests.rs"]
mod sources_tests;

#[cfg(test)]
#[path = "sources_usage_tests.rs"]
mod sources_usage_tests;
