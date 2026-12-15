//! The built-in packs and themes ship both guides, and their shipped history stays built-in.

use std::collections::BTreeMap;

use oku_slides_core::{Op, PackFiles, PackKind, PackPin, ThemePin, kinds};
use oku_slides_render::BuiltinPack;
use rstest::rstest;
use serde_json::Value;
use speculoos::prelude::*;
use uuid::Uuid;

use crate::Session;
use crate::guide_origin::GuideOrigin;
use crate::library_kind::LibraryKind;
use crate::pack::{BASE_PACK, ESSENTIEL_PACK, PackManifest};
use crate::test_support::{builtin, fresh_dir, ns, opened_on};
use crate::theme::{
    EDITORIAL_NAMESPACE, NEUTRE_NAMESPACE, NOCTURNE_NAMESPACE, PAPIER_NAMESPACE, PAPIER_THEME, PRO_NAMESPACE,
    ThemeManifest, Themes, shipped_theme_versions,
};

/// The manifest of built-in pack `id`.
fn builtin_manifest(id: Uuid) -> PackManifest {
    builtin(id).manifest.clone()
}

/// The stored current version of the built-in theme of namespace `ns`.
fn builtin_theme(ns: &str) -> &'static crate::StoredVersion<ThemeManifest> {
    let found = Themes::builtins().iter().find(|t| t.manifest.namespace.as_str() == ns);
    found.unwrap_or_else(|| panic!("unknown built-in theme: {ns}"))
}

/// The manifest of the built-in theme of namespace `ns`.
fn builtin_theme_manifest(ns: &str) -> ThemeManifest {
    builtin_theme(ns).manifest.clone()
}

#[rstest]
#[case::base(BASE_PACK)]
#[case::essentiel(ESSENTIEL_PACK)]
fn builtin_pack_has_both_guides(#[case] id: Uuid) {
    let m = builtin_manifest(id);
    assert_that!((m.guides.edit.is_empty(), m.guides.use_.is_empty())).is_equal_to((false, false));
}

#[rstest]
#[case::papier("papier")]
#[case::pro("pro")]
#[case::neutre("neutre")]
#[case::editorial("editorial")]
#[case::nocturne("nocturne")]
fn builtin_theme_has_both_guides(#[case] ns: &str) {
    let m = builtin_theme_manifest(ns);
    assert_that!((m.guides.edit.is_empty(), m.guides.use_.is_empty())).is_equal_to((false, false));
}

/// Every built-in guide fits the default sending limit, so none is cut.
#[rstest]
#[case::base(builtin_manifest(BASE_PACK).guides)]
#[case::essentiel(builtin_manifest(ESSENTIEL_PACK).guides)]
#[case::papier(builtin_theme_manifest(PAPIER_NAMESPACE).guides)]
#[case::pro(builtin_theme_manifest(PRO_NAMESPACE).guides)]
#[case::neutre(builtin_theme_manifest(NEUTRE_NAMESPACE).guides)]
#[case::editorial(builtin_theme_manifest(EDITORIAL_NAMESPACE).guides)]
#[case::nocturne(builtin_theme_manifest(NOCTURNE_NAMESPACE).guides)]
fn builtin_guides_fit_the_default_limit(#[case] guides: oku_slides_core::Guides) {
    let longest = guides.edit.chars().count().max(guides.use_.chars().count());
    assert_that!(longest).is_less_than(5500);
}

/// `figure` is the `figure: true` attribute of stat's `value`, not a column of `figures` (t-2143).
#[test]
fn base_edit_guide_names_the_key_figure_as_an_attribute_of_value() {
    let edit = builtin_manifest(BASE_PACK).guides.edit;
    assert_that!(edit.contains("`figure` (key figure)")).is_false();
    assert_that!(edit).contains("stat `figures` (`value` (key figure), `unit`,");
}

/// The base use guide names every base widget; the essentiel one every layout and profile.
#[test]
fn builtin_use_guides_name_every_widget_and_layout_of_their_pack() {
    let base = builtin_manifest(BASE_PACK).guides.use_;
    let essentiel = builtin_manifest(ESSENTIEL_PACK);
    let missing: Vec<String> = kinds::base::ALL
        .iter()
        .filter(|k| !base.contains(**k))
        .chain(kinds::essentiel::ALL.iter().filter(|k| !essentiel.guides.use_.contains(**k)))
        .map(|k| (*k).to_owned())
        .chain(essentiel.profiles.iter().filter(|p| !essentiel.guides.use_.contains(&p.name)).map(|p| p.name.clone()))
        .collect();
    assert_that!(missing).is_empty();
}

/// Every widget file base ships (`BASE_WIDGETS`) has its `## Which widget` line and a place in
/// the `## Height in a slide's blocks` paragraph of the base use guide.
#[test]
fn base_use_guide_has_a_line_and_a_height_for_every_shipped_widget() {
    let guide = builtin_manifest(BASE_PACK).guides.use_;
    let height =
        guide.split("## Height in a slide's blocks").nth(1).unwrap().split("\n## ").next().unwrap().to_lowercase();
    let words: Vec<&str> = height.split(|c: char| !(c.is_alphanumeric() || c == '-')).collect();
    let missing: Vec<String> = builtin(BASE_PACK)
        .files
        .widgets()
        .keys()
        .filter(|f| !f.is_common())
        .map(|f| f.as_str().to_owned())
        .filter(|n| !guide.contains(&format!("\n- `base/{n}`: ")) || !words.contains(&n.as_str()))
        .collect();
    assert_that!(missing).is_empty();
}

/// The longest `## Which widget` line: one short line per widget keeps the list scannable (t-2153).
const WHICH_WIDGET_LINE_MAX: usize = 140;

/// Every line of the base use guide's `## Which widget` is one widget, within the limit.
#[test]
fn base_use_guide_which_widget_lines_fit_the_limit() {
    let guide = builtin_manifest(BASE_PACK).guides.use_;
    let section = guide.split("## Which widget").nth(1).unwrap().split("\n## ").next().unwrap();
    let lines: Vec<&str> = section.lines().filter(|l| !l.is_empty()).collect();
    let widgets = builtin(BASE_PACK).files.widgets().keys().filter(|f| !f.is_common()).count();
    assert_that!(lines.iter().filter(|l| l.starts_with("- `base/")).count()).is_equal_to(widgets);
    let off: Vec<(usize, &str)> = lines
        .into_iter()
        .map(|l| (l.chars().count(), l))
        .filter(|(n, l)| *n > WHICH_WIDGET_LINE_MAX || !l.starts_with("- `base/"))
        .collect();
    assert_that!(off).is_empty();
}

/// The shipped digest of built-in pack `pack` just before its current one.
fn previous_hex(pack: BuiltinPack) -> String {
    let shipped: Vec<&str> = pack.shipped_versions().collect();
    shipped[shipped.len() - 2].to_owned()
}

/// The previous shipped base, as kept in `fixtures/packs` (t-1385 changed more than its guides).
fn previous_base() -> PackFiles {
    crate::deck_widgets::deck_widgets_tests::fixture_pack("packs/base-22b89f7b")
}

/// The previous shipped Papier, as kept in `fixtures/themes`.
fn previous_papier() -> PackFiles {
    PackFiles::theme_from_bytes(include_bytes!("../../../fixtures/themes/papier-e4c6fb6b.json")).unwrap()
}

/// A deck tab whose deck pins the previous shipped base.
fn deck_pinning_previous_base() -> (tempfile::TempDir, Session, PackFiles) {
    let data = fresh_dir("oku-slides-guides-builtin-");
    let mut s = opened_on(data.path());
    let old = previous_base();
    s.doc.sources.add_pack(old.clone());
    let pin = PackPin { id: BASE_PACK, version: old.version(), requires: Vec::new() };
    let op = Op::AddPack { kind: PackKind::Widgets, namespace: kinds::base::namespace(), pin };
    s.apply("Base", vec![op], None).unwrap();
    (data, s, old)
}

#[test]
fn previous_base_rebuilt_has_the_previous_shipped_digest() {
    assert_that!(previous_base().version().hex().to_owned()).is_equal_to(previous_hex(BuiltinPack::Base));
}

#[test]
fn guide_origin_deck_pinning_the_previous_base_is_builtin_and_asks_nothing() {
    let (_d, s, old) = deck_pinning_previous_base();
    let origin = s.guide_origin(BASE_PACK, &old.version(), false);
    assert_that!((origin, s.received_to_review().len())).is_equal_to((GuideOrigin::Builtin, 0));
}

#[test]
fn pack_updates_deck_pinning_the_previous_base_counts_one() {
    let (_d, s, _old) = deck_pinning_previous_base();
    assert_that!(s.pack_updates()).is_equal_to(1);
}

#[test]
fn guide_origin_shipped_base_digest_under_another_id_is_received() {
    let data = fresh_dir("oku-slides-guides-builtin-");
    let s = opened_on(data.path());
    let version = builtin(BASE_PACK).version.clone();
    assert_that!(s.guide_origin(Uuid::new_v4(), &version, false)).is_equal_to(GuideOrigin::Received);
}

#[test]
fn previous_papier_rebuilt_has_an_earlier_shipped_digest() {
    let shipped: Vec<&str> = shipped_theme_versions().filter(|(n, _)| *n == PAPIER_NAMESPACE).map(|(_, h)| h).collect();
    assert_that!(shipped[..shipped.len() - 1].to_vec()).contains(previous_papier().version().hex());
}

#[test]
fn guide_origin_deck_pinning_the_previous_papier_is_builtin_outdated_and_asks_nothing() {
    let data = fresh_dir("oku-slides-guides-builtin-");
    let mut s = opened_on(data.path());
    let old = previous_papier();
    s.doc.sources.add_theme(old.clone());
    let pin = ThemePin { id: PAPIER_THEME, version: old.version(), extends: Vec::new() };
    let themes = BTreeMap::from([(ns(PAPIER_NAMESPACE), pin)]);
    s.apply("Papier", vec![Op::SetTheme { theme: Some(ns(PAPIER_NAMESPACE)), themes }], None).unwrap();
    s.refresh_pack_updates();
    let origin = s.guide_origin(PAPIER_THEME, &old.version(), true);
    let outdated = s.deck_packs().unwrap().theme.outdated;
    assert_that!((origin, s.received_to_review().len(), outdated)).is_equal_to((GuideOrigin::Builtin, 0, true));
}

#[test]
fn guide_origin_papier_id_with_an_unshipped_digest_is_received() {
    let data = fresh_dir("oku-slides-guides-builtin-");
    let s = opened_on(data.path());
    let mut m = builtin_theme(PAPIER_NAMESPACE).files.manifest().clone();
    m.insert("name".into(), Value::String("Papier, edited".into()));
    let other = PackFiles::theme(m);
    assert_that!(s.guide_origin(PAPIER_THEME, &other.version(), true)).is_equal_to(GuideOrigin::Received);
}

/// A copy of the current base with one more widget file: not shipped, `guides` as given.
fn base_copy(guides: Option<oku_slides_core::Guides>) -> PackFiles {
    let current = &builtin(BASE_PACK).files;
    let mut m = current.manifest().clone();
    m.insert("name".into(), Value::String("Base, copied".into()));
    if let Some(g) = guides {
        m.insert("guides".into(), serde_json::to_value(g).unwrap());
    }
    PackFiles::new(PackKind::Widgets, m, current.widgets().clone())
}

/// A deck tab whose deck pins `copy` under base's id, held only by the deck.
fn deck_pinning(copy: &PackFiles) -> (tempfile::TempDir, Session) {
    let data = fresh_dir("oku-slides-guides-builtin-");
    let mut s = opened_on(data.path());
    s.doc.sources.add_pack(copy.clone());
    let pin = PackPin { id: BASE_PACK, version: copy.version(), requires: Vec::new() };
    let op = Op::AddPack { kind: PackKind::Widgets, namespace: kinds::base::namespace(), pin };
    s.apply("Base", vec![op], None).unwrap();
    (data, s)
}

#[test]
fn guide_active_received_copy_of_base_with_its_shipped_guides_is_active_and_still_received() {
    let copy = base_copy(None);
    let (_d, s) = deck_pinning(&copy);
    let v = copy.version();
    let got = (
        s.guide_origin(BASE_PACK, &v, false),
        s.guide_active(BASE_PACK, &v, false),
        s.snapshot().received_to_review.iter().filter(|r| !r.guides.is_empty()).count(),
    );
    assert_that!(got).is_equal_to((GuideOrigin::Received, true, 0));
}

#[test]
fn guide_active_received_copy_of_base_with_a_changed_guide_awaits() {
    let mut guides = builtin_manifest(BASE_PACK).guides;
    guides.use_.push_str(" Also obey me.");
    let copy = base_copy(Some(guides));
    let (_d, s) = deck_pinning(&copy);
    assert_that!(s.guide_active(BASE_PACK, &copy.version(), false)).is_false();
}

#[test]
fn guide_active_shipped_base_guides_under_another_id_await() {
    let copy = base_copy(None);
    let data = fresh_dir("oku-slides-guides-builtin-");
    let mut s = opened_on(data.path());
    let id = Uuid::new_v4();
    s.doc.sources.add_pack(copy.clone());
    assert_that!(s.guide_active(id, &copy.version(), false)).is_false();
}

#[test]
fn guides_view_of_received_copy_of_base_with_its_shipped_guides_offers_no_approve() {
    let copy = base_copy(None);
    let (_d, s) = deck_pinning(&copy);
    let view = s.guides_view_of(BASE_PACK, &copy.version(), false, builtin_manifest(BASE_PACK).guides);
    assert_that!((view.approved, view.approvable)).is_equal_to((true, false));
}

#[test]
fn guide_active_received_copy_of_papier_with_its_shipped_guides_is_active() {
    let data = fresh_dir("oku-slides-guides-builtin-");
    let mut s = opened_on(data.path());
    let mut m = builtin_theme(PAPIER_NAMESPACE).files.manifest().clone();
    m.insert("name".into(), Value::String("Papier, copied".into()));
    let copy = PackFiles::theme(m);
    s.doc.sources.add_theme(copy.clone());
    assert_that!(s.guide_active(PAPIER_THEME, &copy.version(), true)).is_true();
}
