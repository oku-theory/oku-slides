//! La bibliothèque des packs : un rangement par sorte (widgets, layouts), un seul espace de noms.
//!
//! Chaque sorte a son dossier (`<data>/widgets`, `<data>/layouts`) et sa
//! [`Library`] ; un pack n'appartient qu'à une sorte, celle de ses fichiers.
//! Un espace de noms n'appartient qu'à un pack ou à un thème, toutes sortes
//! confondues (`NamespaceTaken`) : la bibliothèque des packs garde un clone de
//! celle des thèmes (même index) pour le vérifier. Une version d'un pack connu
//! sous l'autre sorte est refusée (`PackKindChanged`).

use std::collections::BTreeMap;
use std::path::PathBuf;

use snafu::{ResultExt, ensure};
use uuid::Uuid;

use oku_slides_core::{Guides, Namespace, PackFiles, PackKind, PackScope, PackVersion, ThemeManifest, now_created};
use oku_slides_platform::storage::Storage;

use crate::Result;
use crate::agent::bounds::label;
use crate::error::{
    LeaseMissingSnafu, NamespaceReservedSnafu, NamespaceTakenSnafu, PackJsonSnafu, PackKindChangedSnafu, ThemeJsonSnafu,
};
use crate::guide_approvals::GuideApprovals;
use crate::knowledge_approvals::KnowledgeApprovals;
use crate::library::{DraftLock, DraftWrite, Library, builtin_owner, draft_lock, may_own};
use crate::library_kind::{Layouts, StoredVersion, Widgets};
use crate::namespace_slug::library_namespace;
use crate::pack::{PackInfo, PackManifest, Relation};
use crate::pack_lease::{LeaseScope, PackLease, covers};
use crate::pack_library::write_session_version;
use crate::theme::{ThemeLibrary, default_namespace};

/// Appelle `$body` avec `$l`, la bibliothèque de la sorte `$kind`.
macro_rules! by_kind {
    ($self:ident, $kind:expr, $l:ident => $body:expr) => {
        match $kind {
            PackKind::Widgets => {
                let $l = &$self.widgets;
                $body
            }
            PackKind::Layouts => {
                let $l = &$self.layouts;
                $body
            }
        }
    };
}

/// La bibliothèque des packs de widgets et de layouts, intégrés compris.
#[derive(Debug, Clone)]
pub struct PackLibrary {
    widgets: Library<Widgets>,
    layouts: Library<Layouts>,
    /// Les thèmes, pour l'unicité des espaces de noms entre les trois sortes.
    themes: ThemeLibrary,
    /// The lease key of this library; `None` without both directories.
    lease_scope: Option<LeaseScope>,
    /// The lease key of its theme library; `None` without its directory.
    theme_scope: Option<LeaseScope>,
    /// The versions whose guides the user approved; shared by clones.
    guide_approvals: GuideApprovals,
    /// The deck knowledge texts the user approved, by hash; shared by clones.
    knowledge_approvals: KnowledgeApprovals,
}

/// What a draft created empty is: a library pack or a library theme.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DraftKind {
    /// A widget or layout pack, leased in the pack scope.
    Pack,
    /// A theme, leased in the theme scope.
    Theme,
}

/// The lease of the new pack or theme `id` in `scope`, under `lock`; `None` without a scope.
fn created_lease(lock: &DraftLock, scope: Option<&LeaseScope>, id: Uuid, name: &str) -> Result<Option<PackLease>> {
    let name = label(name);
    scope.map(|scope| PackLease::try_take(lock, scope, id, &name, &name)).transpose()
}

/// L'autre sorte que `kind`.
fn other(kind: PackKind) -> PackKind {
    match kind {
        PackKind::Widgets => PackKind::Layouts,
        PackKind::Layouts => PackKind::Widgets,
    }
}

impl PackLibrary {
    /// `widgets` et `layouts` : les dossiers de chaque sorte, créés à la première écriture.
    ///
    /// `themes` : la bibliothèque des thèmes de la même session (un clone partage son index).
    #[must_use]
    pub fn new(widgets: Option<PathBuf>, layouts: Option<PathBuf>, themes: ThemeLibrary, storage: Storage) -> Self {
        let guide_approvals = GuideApprovals::load(None, storage.clone());
        let knowledge_approvals = KnowledgeApprovals::load(None, storage.clone());
        let (widgets, layouts) = (Library::new(widgets, storage.clone()), Library::new(layouts, storage));
        let lease_scope = widgets.dir().zip(layouts.dir()).map(|(w, l)| LeaseScope::new(w, l));
        let theme_scope = themes.dir().map(LeaseScope::themes);
        Self { widgets, layouts, themes, lease_scope, theme_scope, guide_approvals, knowledge_approvals }
    }

    /// The versions whose guides the user approved.
    #[must_use]
    pub fn guide_approvals(&self) -> &GuideApprovals {
        &self.guide_approvals
    }

    /// The deck knowledge texts the user approved.
    #[must_use]
    pub(crate) fn knowledge_approvals(&self) -> &KnowledgeApprovals {
        &self.knowledge_approvals
    }

    /// This library's lease key; None without both directories.
    #[must_use]
    pub(crate) fn lease_scope(&self) -> Option<&LeaseScope> {
        self.lease_scope.as_ref()
    }

    /// The lease key of its theme library; None without its directory.
    #[must_use]
    pub(crate) fn theme_scope(&self) -> Option<&LeaseScope> {
        self.theme_scope.as_ref()
    }

    /// Les packs de l'utilisateur (`paths.widgets` et `paths.layouts` des réglages), et les intégrés.
    ///
    /// Ses thèmes sont ceux de l'utilisateur ([`ThemeLibrary::user`]).
    #[must_use]
    pub fn user(platform: &oku_slides_platform::Platform) -> Self {
        Self::with_themes(platform, ThemeLibrary::user(platform))
    }

    /// Comme [`Self::user`], avec la bibliothèque des thèmes `themes` (celle de la session).
    #[must_use]
    pub fn with_themes(platform: &oku_slides_platform::Platform, themes: ThemeLibrary) -> Self {
        let paths = &platform.settings.paths;
        let mut library = Self::new(Some(paths.widgets()), Some(paths.layouts()), themes, platform.storage.clone());
        library.guide_approvals = GuideApprovals::load(Some(paths.guide_approvals()), platform.storage.clone());
        library.knowledge_approvals =
            KnowledgeApprovals::load(Some(paths.knowledge_approvals()), platform.storage.clone());
        library
    }

    /// La bibliothèque des thèmes que celle-ci consulte.
    #[must_use]
    pub fn themes(&self) -> &ThemeLibrary {
        &self.themes
    }

    /// Un pack intégré à l'app, de l'une ou l'autre sorte ?
    #[must_use]
    pub fn is_builtin(id: Uuid) -> bool {
        Library::<Widgets>::is_builtin(id) || Library::<Layouts>::is_builtin(id)
    }

    /// La sorte du pack `id` : celle qui le connaît ; inconnu, les widgets.
    #[must_use]
    pub fn kind_of(&self, id: Uuid) -> PackKind {
        if Library::<Layouts>::is_builtin(id) || (!Library::<Widgets>::is_builtin(id) && self.layouts.knows(id)) {
            PackKind::Layouts
        } else {
            PackKind::Widgets
        }
    }

    /// Les versions de `id`, chargées : l'intégrée d'abord, puis celles de l'utilisateur.
    #[must_use]
    pub fn versions(&self, id: Uuid) -> Vec<StoredVersion<PackManifest>> {
        by_kind!(self, self.kind_of(id), l => l.versions(id))
    }

    /// Les fichiers de la version `v` du pack `id`.
    #[must_use]
    pub fn version(&self, id: Uuid, v: &PackVersion) -> Option<PackFiles> {
        by_kind!(self, self.kind_of(id), l => l.version(id, v))
    }

    /// La version courante du pack `id` ; `None` pour un pack inconnu.
    #[must_use]
    pub fn current(&self, id: Uuid) -> Option<PackVersion> {
        by_kind!(self, self.kind_of(id), l => l.current(id))
    }

    /// La version courante du pack `id`, lue (voir [`Library::current_version`]).
    #[must_use]
    pub fn current_version(&self, id: Uuid) -> Option<StoredVersion<PackManifest>> {
        by_kind!(self, self.kind_of(id), l => l.current_version(id))
    }

    /// La version `v` de `id` est-elle arrivée avec un deck reçu ?
    #[must_use]
    pub fn is_received(&self, id: Uuid, v: &PackVersion) -> bool {
        by_kind!(self, self.kind_of(id), l => l.is_received(id, v))
    }

    /// Makes the next new write of version `v`, of pack kind `kind`, received (see `Library::taint`).
    pub(crate) fn taint_pack(&self, v: &PackVersion, kind: PackKind) {
        by_kind!(self, kind, l => l.taint(v));
    }

    /// Like [`Self::is_received`], failing closed: an unreadable mark counts as received.
    pub(crate) fn is_received_or_unreadable(&self, id: Uuid, v: &PackVersion) -> bool {
        by_kind!(self, self.kind_of(id), l => l.is_received_or_unreadable(id, v))
    }

    /// Refuse `files` pour `id` si l'autre sorte connaît ce pack, ou si l'autre sorte ou un thème a son espace de noms.
    fn check_kinds(&self, id: Uuid, files: &PackFiles) -> Result<()> {
        let kind = files.kind();
        let elsewhere = by_kind!(self, other(kind), l => l.knows(id));
        ensure!(!elsewhere, PackKindChangedSnafu { id, found: kind.files_dir() });
        // Un manifeste illisible est refusé ensuite, par la bibliothèque de sa sorte.
        if let Ok(manifest) = PackManifest::from_files(files) {
            let ns = &manifest.namespace;
            let owner = by_kind!(self, other(kind), l => l.owner_of(ns)).or_else(|| self.themes.owner_of(ns));
            if let Some(owner) = owner {
                return NamespaceTakenSnafu { namespace: ns.as_str(), owner: owner.to_string() }.fail()?;
            }
        }
        Ok(())
    }

    /// Checks that theme `id` can take namespace `ns` in the library.
    ///
    /// Neither `deck` nor `deck-layouts` (`NamespaceReserved`), nor that of a pack
    /// (built-in included) or of another theme (`NamespaceTaken`). The theme that
    /// already holds it keeps it: a new version passes.
    ///
    /// # Errors
    ///
    /// Fails if `ns` is reserved (`NamespaceReserved`) or held by a pack or another theme
    /// (`NamespaceTaken`).
    pub fn check_theme(&self, id: Uuid, ns: &Namespace) -> Result<()> {
        ensure!(!ns.is_deck() && !ns.is_deck_layouts(), NamespaceReservedSnafu { namespace: ns.as_str() });
        let pack = builtin_owner(ns)
            .or_else(|| PackKind::ALL.into_iter().find_map(|k| by_kind!(self, k, l => l.owner_of(ns))));
        let owner = pack.or_else(|| self.themes.owner_of(ns).filter(|owner| *owner != id));
        if let Some(owner) = owner {
            return NamespaceTakenSnafu { namespace: ns.as_str(), owner: owner.to_string() }.fail()?;
        }
        Ok(())
    }

    /// Adds a version, under the kind of its files (see [`Library::add_version`]).
    ///
    /// # Errors
    ///
    /// Fails if `id` is already a pack of another kind (`PackKindChanged`), if the namespace is taken
    /// elsewhere, or like [`Library::add_version`].
    pub fn add_version(&self, id: Uuid, files: &PackFiles) -> Result<bool> {
        self.check_kinds(id, files)?;
        by_kind!(self, files.kind(), l => l.add_version(id, files))
    }

    /// Adds a version that arrived with a deck (see [`Library::receive_version`]).
    ///
    /// # Errors
    ///
    /// Fails if `id` is already a pack of another kind (`PackKindChanged`), if the namespace is taken
    /// elsewhere, or like [`Library::receive_version`].
    pub fn receive_version(&self, id: Uuid, files: &PackFiles) -> Result<bool> {
        self.check_kinds(id, files)?;
        by_kind!(self, files.kind(), l => l.receive_version(id, files))
    }

    /// Checks that a received version could be added, writing nothing (see [`Library::check_receive`]).
    ///
    /// # Errors
    ///
    /// Fails like [`Self::receive_version`] would before any write.
    pub(crate) fn check_receive(&self, id: Uuid, files: &PackFiles) -> Result<()> {
        self.check_kinds(id, files)?;
        by_kind!(self, files.kind(), l => l.check_receive(id, files))
    }

    /// Whether either kind's library has a version of pack `id`, built-in included.
    pub(crate) fn knows(&self, id: Uuid) -> bool {
        self.widgets.knows(id) || self.layouts.knows(id)
    }

    /// Makes version `v` current for pack `id`.
    ///
    /// # Errors
    ///
    /// Fails like [`Library::set_current`]: unknown pack or version, failed write.
    pub fn set_current(&self, id: Uuid, v: &PackVersion) -> Result<()> {
        by_kind!(self, self.kind_of(id), l => l.set_current(id, v))
    }

    /// The built-in version pack `id`'s current version is behind (see [`Library::builtin_ahead`]).
    #[must_use]
    pub fn builtin_ahead(&self, id: Uuid) -> Option<PackVersion> {
        by_kind!(self, self.kind_of(id), l => l.builtin_ahead(id))
    }

    /// Pack `id` follows its built-in again (see [`Library::follow_builtin`]).
    ///
    /// # Errors
    ///
    /// Fails for a pack without a built-in or a failed write.
    pub fn follow_builtin(&self, id: Uuid) -> Result<()> {
        by_kind!(self, self.kind_of(id), l => l.follow_builtin(id))
    }

    /// Pack `id` keeps its current version until the next built-in (see [`Library::keep_mine`]).
    ///
    /// # Errors
    ///
    /// Fails for a pack without a built-in or a failed write.
    pub fn keep_mine(&self, id: Uuid) -> Result<()> {
        by_kind!(self, self.kind_of(id), l => l.keep_mine(id))
    }

    /// Comment enregistrer le brouillon `draft` du pack `id` (voir [`Library::draft_write`]).
    pub(crate) fn draft_write(&self, lock: &DraftLock, id: Uuid, draft: Option<&PackVersion>) -> DraftWrite {
        by_kind!(self, self.kind_of(id), l => l.draft_write(lock, id, draft))
    }

    /// Écrit le brouillon `files`, dans la sorte de ses fichiers (voir [`Library::save_draft`]).
    pub(crate) fn save_draft(
        &self,
        lock: &DraftLock,
        id: Uuid,
        write: &DraftWrite,
        files: &PackFiles,
    ) -> Result<PackVersion> {
        self.check_kinds(id, files)?;
        by_kind!(self, files.kind(), l => l.save_draft(lock, id, write, files))
    }

    /// La version `v` du pack `id` est-elle figée (voir [`Library::is_frozen`]) ?
    pub(crate) fn is_frozen(&self, id: Uuid, v: &PackVersion) -> bool {
        by_kind!(self, self.kind_of(id), l => l.is_frozen(id, v))
    }

    /// Whether version `v` of pack `id`, of `kind`, is an orphan draft (`Library::is_orphan`).
    pub(crate) fn is_orphan_draft(&self, kind: PackKind, id: Uuid, v: &PackVersion) -> bool {
        by_kind!(self, kind, l => l.is_orphan(id, v))
    }

    /// The packs of `kind` that may be orphan drafts (see [`Library::orphan_candidates`]).
    pub(crate) fn orphan_candidates(&self, kind: PackKind) -> Vec<(Uuid, PackVersion)> {
        by_kind!(self, kind, l => l.orphan_candidates())
    }

    /// L'index liste-t-il la version `v` du pack `id` ? Sans rien charger.
    pub(crate) fn lists(&self, id: Uuid, v: &PackVersion) -> bool {
        by_kind!(self, self.kind_of(id), l => l.lists(id, v))
    }

    /// Fige la version `files` du pack `id` (voir [`Library::adopt`]).
    pub(crate) fn adopt(&self, lock: &DraftLock, id: Uuid, files: &PackFiles) -> Result<()> {
        self.check_kinds(id, files)?;
        by_kind!(self, files.kind(), l => l.adopt(lock, id, files))
    }

    /// `a` par rapport à `b` dans le pack `id`, par la chaîne des `parent`.
    #[must_use]
    pub fn relation(&self, id: Uuid, a: &PackVersion, b: &PackVersion) -> Relation {
        by_kind!(self, self.kind_of(id), l => l.relation(id, a, b))
    }

    /// Deletes the user's pack `id` (see [`Library::delete`]).
    ///
    /// # Errors
    ///
    /// Fails like [`Library::delete`]: missing folder or failed deletion.
    pub fn delete(&self, id: Uuid) -> Result<()> {
        by_kind!(self, self.kind_of(id), l => l.delete(id))
    }

    /// Creates an empty library pack of `kind` named `name`: its new id.
    ///
    /// Under one `draft_lock`: a free namespace drawn from `name` (`pack` when
    /// it has no letter), a manifest with no widget, the new pack's lease
    /// (with a lease scope) as the write's witness, then the write; the lease
    /// drops with the lock. `draft_lock` is per process: two processes sharing
    /// the library may still race for one namespace (ticketed).
    ///
    /// # Errors
    ///
    /// The namespace, manifest and library write errors.
    ///
    /// # Blocking
    ///
    /// Takes `DRAFTS` and writes the library.
    pub(crate) fn create_empty_pack(&self, kind: PackKind, name: &str) -> Result<Uuid> {
        let id = Uuid::new_v4();
        let lock = draft_lock();
        let manifest = PackManifest {
            id,
            name: name.to_owned(),
            namespace: library_namespace(self, name, "pack")?,
            requires: Vec::new(),
            description: String::new(),
            parent: None,
            created: now_created(),
            scope: PackScope::Library,
            profiles: Vec::new(),
            examples: BTreeMap::new(),
            styles: BTreeMap::new(),
            tokens: Vec::new(),
            order: Vec::new(),
            guides: Guides::default(),
            data: BTreeMap::new(),
        };
        let files = manifest.to_files(kind, BTreeMap::new()).context(PackJsonSnafu { id })?;
        let write = self.draft_write(&lock, id, None);
        debug_assert!(matches!(write, DraftWrite::New), "a new id is never in the library");
        let lease = created_lease(&lock, self.lease_scope(), id, name)?;
        let version = write_session_version(self, &lock, id, &write, &files, lease.as_ref())?;
        let marked = by_kind!(self, kind, l => l.mark_created_empty(&lock, id, &version));
        warn_unmarked(id, marked);
        drop(lease);
        drop(lock);
        Ok(id)
    }

    /// Creates an empty library theme named `name`, extending the default theme: its new id.
    ///
    /// Under one `draft_lock`, as [`Self::create_empty_pack`]: a free
    /// namespace (`theme` when the name has no letter), no token, the new
    /// theme's lease checked with `covers`, then the theme library's
    /// `save_draft`. `draft_lock` is per process: the cross-process race is accepted (t-1251).
    ///
    /// # Errors
    ///
    /// The namespace, manifest and library write errors.
    ///
    /// # Blocking
    ///
    /// Takes `DRAFTS` and writes the theme library.
    pub(crate) fn create_empty_theme(&self, name: &str) -> Result<Uuid> {
        let id = Uuid::new_v4();
        let lock = draft_lock();
        let manifest = ThemeManifest {
            id,
            name: name.to_owned(),
            namespace: library_namespace(self, name, "theme")?,
            extends: vec![default_namespace()?],
            description: String::new(),
            parent: None,
            created: now_created(),
            tokens: serde_json::Map::new(),
            guides: Guides::default(),
        };
        self.check_theme(id, &manifest.namespace)?;
        let files = manifest.to_files().context(ThemeJsonSnafu { id })?;
        let write = self.themes.draft_write(&lock, id, None);
        debug_assert!(matches!(write, DraftWrite::New), "a new id is never in the library");
        let lease = created_lease(&lock, self.theme_scope(), id, name)?;
        ensure!(covers(lease.as_ref(), self.theme_scope(), id), LeaseMissingSnafu);
        let version = self.themes.save_draft(&lock, id, &write, &files)?;
        warn_unmarked(id, self.themes.mark_created_empty(&lock, id, &version));
        drop(lease);
        drop(lock);
        Ok(id)
    }

    /// Deletes the draft `id` created empty if nobody touched it: true when deleted.
    ///
    /// Under `draft_lock`, its lease taken with `try_take` (refused: kept, another
    /// tab holds it); deleted only while the library holds exactly one version
    /// of `id`, the creation one (a version saved since keeps it, even undone).
    /// A missing `id` is `Ok(false)`.
    ///
    /// # Errors
    ///
    /// The deletion's errors.
    ///
    /// # Blocking
    ///
    /// Takes `DRAFTS`, reads and may delete in the library.
    pub(crate) fn discard_untouched(&self, kind: DraftKind, id: Uuid) -> Result<bool> {
        self.discard_if(kind, id, |_| true)
    }

    /// `discard_untouched`, deleting only while `still` holds, checked under the same lock.
    ///
    /// # Errors
    ///
    /// The deletion's errors.
    ///
    /// # Blocking
    ///
    /// Takes `DRAFTS`, reads and may delete in the library.
    pub(crate) fn discard_if(&self, kind: DraftKind, id: Uuid, still: impl FnOnce(&Self) -> bool) -> Result<bool> {
        let lock = draft_lock();
        let scope = match kind {
            DraftKind::Pack => self.lease_scope(),
            DraftKind::Theme => self.theme_scope(),
        };
        let held = id.to_string();
        // Refused: another tab holds it, kept.
        let Ok(lease) = scope.map(|scope| PackLease::try_take(&lock, scope, id, &held, &held)).transpose() else {
            return Ok(false);
        };
        // A built-in is never a draft created empty (`workspace.json` is not trusted).
        let (versions, builtin) = match kind {
            DraftKind::Pack => (self.versions(id).len(), Self::is_builtin(id)),
            DraftKind::Theme => (self.themes.versions(id).len(), ThemeLibrary::is_builtin(id)),
        };
        if versions != 1 || builtin || !still(self) {
            return Ok(false);
        }
        match kind {
            DraftKind::Pack => self.delete(id)?,
            DraftKind::Theme => self.themes.delete(id)?,
        }
        drop(lease);
        drop(lock);
        Ok(true)
    }

    /// Les packs de la sorte `kind` dans leur version courante : intégrés d'abord, puis ceux de l'utilisateur, par nom.
    #[must_use]
    pub fn entries(&self, kind: PackKind) -> Vec<StoredVersion<PackManifest>> {
        by_kind!(self, kind, l => l.entries())
    }

    /// La version courante du pack qui porte l'espace de noms `ns`, de l'une ou l'autre sorte.
    ///
    /// Un espace de noms intégré désigne toujours le pack intégré, jamais une copie de l'utilisateur.
    #[must_use]
    pub fn by_namespace(&self, ns: &Namespace) -> Option<StoredVersion<PackManifest>> {
        PackKind::ALL.into_iter().find_map(|kind| self.owned_current(kind, ns))
    }

    /// La version courante du pack de sorte `kind` qui porte l'espace de noms `ns` (R15).
    ///
    /// Un espace de noms intégré n'appartient qu'à son pack intégré : une
    /// copie de l'utilisateur qui le porte n'est jamais un résultat.
    #[must_use]
    pub fn owned_current(&self, kind: PackKind, ns: &Namespace) -> Option<StoredVersion<PackManifest>> {
        self.entries(kind).into_iter().find(|s| Self::owns(s, ns))
    }

    /// Vrai si la version `s` est celle du pack qui porte `ns` : son espace de noms, sans le prendre à un intégré.
    pub(crate) fn owns(s: &StoredVersion<PackManifest>, ns: &Namespace) -> bool {
        s.manifest.namespace == *ns && may_own(s.manifest.id, ns)
    }

    /// Tous les espaces de noms pris dans la bibliothèque, toutes sortes confondues, thèmes compris.
    pub(crate) fn namespaces(&self) -> Vec<Namespace> {
        let packs = PackKind::ALL.into_iter().flat_map(|kind| self.entries(kind)).map(|s| s.manifest.namespace);
        packs.chain(self.themes.entries().into_iter().map(|s| s.manifest.namespace)).collect()
    }

    /// Packs de widgets lus sur le disque par cette instance depuis sa création.
    #[cfg(test)]
    pub(crate) fn widget_scans(&self) -> usize {
        self.widgets.scans()
    }

    /// Les packs de la sorte `kind` dans leur version courante, résumés pour les listes.
    #[must_use]
    pub fn packs(&self, kind: PackKind) -> Vec<PackInfo> {
        self.entries(kind)
            .into_iter()
            .map(|s| PackInfo::of(&s.files, &s.manifest, Self::is_builtin(s.manifest.id), s.received))
            .collect()
    }
}

/// Logs a draft left without its `created-empty` mark: a crash would leave it behind.
fn warn_unmarked(id: Uuid, marked: Result<()>) {
    if let Err(e) = marked {
        tracing::warn!(draft = %id, error = %e.one_line(), "empty draft not marked: never collected as an orphan");
    }
}

#[cfg(test)]
#[path = "library_packs_tests.rs"]
mod library_packs_tests;
