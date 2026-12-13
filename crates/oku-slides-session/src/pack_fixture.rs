//! Decks and libraries with a pack update to offer, for other crates' tests.
#![expect(clippy::panic, reason = "a test-support fixture: a setup that fails is the calling test failing")]

use oku_slides_core::{Guides, Namespace, Op, PackKind, PackPin, PackScope};

use crate::Session;
use crate::pack::PackManifest;

/// Pins a new user widget pack in an older version than the library's current one.
///
/// The library of `s` gets v0, then v1 (current); the deck pins v0, so the packs panel
/// offers "Use mine" and "Make current" on it. Returns the namespace it is pinned under.
///
/// # Panics
///
/// If the library or the deck refuses the pack: a broken test setup.
pub fn pin_behind_library(s: &mut Session) -> Namespace {
    let id = uuid::Uuid::new_v4();
    let namespace =
        Namespace::parse(&format!("t{}", id.simple())).unwrap_or_else(|| panic!("namespace of a test pack: {id}"));
    let manifest = |parent: Option<&oku_slides_core::PackVersion>, created: &str| PackManifest {
        id,
        name: "Charte".into(),
        namespace: namespace.clone(),
        requires: vec![],
        description: String::new(),
        parent: parent.cloned(),
        created: created.into(),
        scope: PackScope::Library,
        profiles: Vec::new(),
        examples: std::collections::BTreeMap::default(),
        styles: std::collections::BTreeMap::default(),
        tokens: Vec::new(),
        order: Vec::new(),
        guides: Guides::default(),
        data: std::collections::BTreeMap::new(),
    };
    let files = |m: PackManifest| {
        m.to_files(PackKind::Widgets, std::collections::BTreeMap::new())
            .unwrap_or_else(|e| panic!("test pack files: {e}"))
    };
    let v0 = files(manifest(None, "2026-10-01T10:00:00Z"));
    let v1 = files(manifest(Some(&v0.version()), "2026-10-02T10:00:00Z"));
    s.library.add_version(id, &v0).unwrap_or_else(|e| panic!("test pack v0: {}", e.one_line()));
    let pin = PackPin { id, version: v0.version(), requires: Vec::new() };
    let op = Op::AddPack { kind: PackKind::Widgets, namespace: namespace.clone(), pin };
    s.apply("Pack", vec![op], None).unwrap_or_else(|e| panic!("test pack pin: {}", e.one_line()));
    s.library.add_version(id, &v1).unwrap_or_else(|e| panic!("test pack v1: {}", e.one_line()));
    s.library.set_current(id, &v1.version()).unwrap_or_else(|e| panic!("test pack current: {}", e.one_line()));
    namespace
}

/// Makes the library of `s` hold `base` at a local fork of its oldest shipped version.
///
/// The fork is the built-in's files under an older parent, made current: the packs panel
/// then offers "Take the built-in" and "Keep mine" on `base` (t-2162). Returns `base`'s
/// namespace.
///
/// # Panics
///
/// If the library refuses the fork: a broken test setup.
pub fn library_behind_builtin(s: &mut Session) -> Namespace {
    use crate::library_kind::{LibraryKind, Widgets};
    let builtin = crate::library::builtin_versions()
        .iter()
        .find(|b| b.manifest.id == crate::BASE_PACK)
        .unwrap_or_else(|| panic!("built-in base"));
    let oldest = Widgets::shipped(crate::BASE_PACK).first().unwrap_or_else(|| panic!("base shipped history"));
    let mut manifest = builtin.manifest.clone();
    manifest.parent = Some(oldest.clone());
    manifest.created = "2026-12-01T00:00:00Z".into();
    let fork = manifest
        .to_files(PackKind::Widgets, builtin.files.widgets().clone())
        .unwrap_or_else(|e| panic!("base fork files: {e}"));
    s.library.add_version(crate::BASE_PACK, &fork).unwrap_or_else(|e| panic!("base fork: {}", e.one_line()));
    s.library
        .set_current(crate::BASE_PACK, &fork.version())
        .unwrap_or_else(|e| panic!("base fork current: {}", e.one_line()));
    s.refresh_pack_updates();
    builtin.manifest.namespace.clone()
}
