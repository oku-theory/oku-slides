use crate::kinds::base;
use std::io::{Cursor, Write};

use speculoos::prelude::*;

use super::*;
use crate::MAX_SLOT_DEPTH;
use crate::error::{ReplicaErrorKind, SourcesErrorKind};
use oku_slides_i18n::Localize;
use zip::write::SimpleFileOptions;

const MAX: SourceLimits = SourceLimits { replica_bytes: 1 << 24, total_bytes: 1 << 26, compact_after_secs: 0 };

/// Un zip fait à la main, entrée par entrée.
fn zip(entries: &[(&str, &[u8])]) -> Vec<u8> {
    let mut buf = Cursor::new(Vec::new());
    {
        let mut zw = zip::ZipWriter::new(&mut buf);
        for (name, data) in entries {
            zw.start_file(*name, SimpleFileOptions::default()).unwrap();
            zw.write_all(data).unwrap();
        }
        zw.finish().unwrap();
    }
    buf.into_inner()
}

const MANIFEST: &[u8] = br#"{"format":"oku-slides-sources","version":18}"#;
/// L'ancien `deck.json` (sources v1) : ignoré depuis les sources v2.
const DECK_JSON: &[u8] = br#"{"slides":[]}"#;

/// Un `deck.loro` valide : le snapshot d'un deck vide.
fn deck_loro() -> Vec<u8> {
    let empty = Deck::from_json(std::str::from_utf8(DECK_JSON).unwrap()).unwrap();
    DeckReplica::new(&empty, crate::test_registry::shared()).unwrap().snapshot().unwrap()
}

/// `roadmap.json`, sans thème : la version de thème qu'il référence n'est
/// pas embarquée ici ; chaque test de thème pose la sienne.
fn roadmap() -> Deck {
    let mut deck = Deck::from_json(include_str!("../../../fixtures/roadmap.json")).unwrap();
    deck.theme = None;
    deck
}

#[test]
fn from_zip_not_a_zip_returns_unreadable() {
    let err = SourceBundle::from_zip(b"pas un zip", MAX, crate::test_registry::shared()).unwrap_err();
    assert_that!(err.kind()).is_equal_to(SourcesErrorKind::Unreadable);
}

#[test]
fn from_zip_without_manifest_returns_not_sources() {
    let err =
        SourceBundle::from_zip(&zip(&[("deck.loro", &deck_loro())]), MAX, crate::test_registry::shared()).unwrap_err();
    assert_that!(err.kind()).is_equal_to(SourcesErrorKind::NotSources);
}

#[test]
fn from_zip_other_format_returns_not_sources() {
    let manifest = br#"{"format":"slider-sources","version":2}"#;
    let err = SourceBundle::from_zip(
        &zip(&[("manifest.json", manifest), ("deck.loro", &deck_loro())]),
        MAX,
        crate::test_registry::shared(),
    )
    .unwrap_err();
    assert_that!(err.kind()).is_equal_to(SourcesErrorKind::NotSources);
}

#[test]
fn from_zip_newer_version_returns_unsupported_version() {
    let manifest = br#"{"format":"oku-slides-sources","version":99}"#;
    let err = SourceBundle::from_zip(
        &zip(&[("manifest.json", manifest), ("deck.loro", &deck_loro())]),
        MAX,
        crate::test_registry::shared(),
    )
    .unwrap_err();
    assert_that!(err.kind()).is_equal_to(SourcesErrorKind::UnsupportedVersion);
}

/// Sources v4 : un pack à un seul `widgets.typ`, qui ne se relit pas en v5.
#[test]
fn from_zip_with_sources_version_4_returns_not_sources() {
    let manifest = br#"{"format":"oku-slides-sources","version":4}"#;
    let err = SourceBundle::from_zip(
        &zip(&[("manifest.json", manifest), ("deck.loro", &deck_loro())]),
        MAX,
        crate::test_registry::shared(),
    )
    .unwrap_err();
    assert_that!(err.kind()).is_equal_to(SourcesErrorKind::NotSources);
}

/// Sources older than app v12's (14) are refused without conversion: 6 to 13 hold replicas of
/// formats before 8 (ADR-0016).
#[rstest::rstest]
#[case(6)]
#[case(8)]
#[case(10)]
#[case(12)]
#[case(13)]
fn sources_older_version_zip_is_refused(#[case] version: u32) {
    let manifest = format!(r#"{{"format":"oku-slides-sources","version":{version}}}"#);
    let err = SourceBundle::from_zip(
        &zip(&[("manifest.json", manifest.as_bytes()), ("deck.loro", &deck_loro())]),
        MAX,
        crate::test_registry::shared(),
    )
    .unwrap_err();
    assert_that!(err.kind()).is_equal_to(SourcesErrorKind::NotSources);
}

/// Sources 14 (app v12) to 17 open: their entries keep their shape, the replica read takes
/// the older ones (ADR-0016).
#[rstest::rstest]
#[case(14)]
#[case(15)]
#[case(16)]
#[case(17)]
fn sources_version_from_app_v12_opens(#[case] version: u32) {
    let manifest = format!(r#"{{"format":"oku-slides-sources","version":{version}}}"#);
    let opened = SourceBundle::from_zip(
        &zip(&[("manifest.json", manifest.as_bytes()), ("deck.loro", &deck_loro())]),
        MAX,
        crate::test_registry::shared(),
    )
    .map(|_| ())
    .map_err(|e| e.kind());
    assert_that!(opened).is_equal_to(Ok(()));
}

#[test]
fn from_zip_with_sources_version_19_returns_unsupported_version() {
    let manifest = br#"{"format":"oku-slides-sources","version":19}"#;
    let err = SourceBundle::from_zip(
        &zip(&[("manifest.json", manifest), ("deck.loro", &deck_loro())]),
        MAX,
        crate::test_registry::shared(),
    )
    .unwrap_err();
    assert_that!(err.kind()).is_equal_to(SourcesErrorKind::UnsupportedVersion);
    let fr = oku_slides_i18n::Localizer::new(Some("fr"));
    assert_that!(oku_slides_i18n::Localize::localize(&err, &fr)).is_equal_to(fr.tr("sources-unsupported-version"));
}

#[test]
fn to_zip_writes_sources_version_18() {
    let zip = SourceBundle::new(roadmap(), crate::test_registry::shared()).unwrap().to_zip().unwrap();
    let mut za = zip::ZipArchive::new(Cursor::new(zip)).unwrap();
    let mut manifest = String::new();
    std::io::Read::read_to_string(&mut za.by_name("manifest.json").unwrap(), &mut manifest).unwrap();
    let manifest: serde_json::Value = serde_json::from_str(&manifest).unwrap();
    assert_that!(manifest["version"]).is_equal_to(serde_json::json!(18));
}

#[test]
fn to_zip_then_from_zip_keeps_the_knowledge_bundle() {
    let mut deck = roadmap();
    for (n, (path, text)) in [("/a.md", "---\ntype: Note\n---\nbody\n"), ("/log.md", "")].into_iter().enumerate() {
        let file = crate::KnowledgeFile { path: path.to_owned(), text: text.to_owned() };
        deck.knowledge.insert(format!("{n:032x}"), file);
    }
    let b = SourceBundle::new(deck.clone(), crate::test_registry::shared()).unwrap();
    let (back, issues) = SourceBundle::from_zip(&b.to_zip().unwrap(), MAX, crate::test_registry::shared()).unwrap();
    assert_that!(issues).is_empty();
    assert_that!(back.deck().knowledge).is_equal_to(&deck.knowledge);
}

// Pins the add-only property: assets are never pruned by what the deck cites, whether an asset
// is cited by knowledge, no longer cited, or never cited.
#[test]
fn add_only_assets_survive_save_load_and_the_deletion_of_the_knowledge_citer() {
    let mut deck = roadmap();
    let mut b = SourceBundle::new(deck.clone(), crate::test_registry::shared()).unwrap();
    let uncited = b.add_asset(b"never cited".to_vec());
    let id = b.add_asset(b"png bytes".to_vec());
    let hex = id.strip_prefix("sha256:").unwrap();
    let file = crate::KnowledgeFile { path: "/a.md".to_owned(), text: format!("![x](/references/assets/{hex}.png)") };
    deck.knowledge.insert(format!("{:032x}", 0), file);
    b.apply(deck.clone(), "cite", None).unwrap();
    assert_that!(crate::knowledge_asset_refs(b.deck())).is_equal_to(std::collections::BTreeSet::from([id.clone()]));
    let (back, _) = SourceBundle::from_zip(&b.to_zip().unwrap(), MAX, crate::test_registry::shared()).unwrap();
    assert_that!(back.assets.contains_key(&id)).is_true();

    deck.knowledge.clear();
    b.apply(deck, "uncite", None).unwrap();
    assert_that!(crate::knowledge_asset_refs(b.deck())).is_equal_to(std::collections::BTreeSet::new());
    let (back, _) = SourceBundle::from_zip(&b.to_zip().unwrap(), MAX, crate::test_registry::shared()).unwrap();
    assert_that!(back.assets.contains_key(&id)).is_true();
    assert_that!(back.assets.contains_key(&uncited)).is_true();
}

#[test]
fn sources_v13_is_refused_with_localized_message_fr() {
    let manifest = br#"{"format":"oku-slides-sources","version":13}"#;
    let entries: &[(&str, &[u8])] = &[("manifest.json", manifest), ("deck.loro", &deck_loro())];
    let err = SourceBundle::from_zip(&zip(entries), MAX, crate::test_registry::shared()).unwrap_err();
    let fr = oku_slides_i18n::Localizer::new(Some("fr"));
    assert_that!(err.kind()).is_equal_to(SourcesErrorKind::NotSources);
    assert_that!(oku_slides_i18n::Localize::localize(&err, &fr)).is_equal_to(fr.tr("sources-not-sources"));
}

#[test]
fn from_zip_version_1_returns_not_sources() {
    let manifest = br#"{"format":"oku-slides-sources","version":1}"#;
    let err = SourceBundle::from_zip(
        &zip(&[("manifest.json", manifest), ("deck.json", DECK_JSON)]),
        MAX,
        crate::test_registry::shared(),
    )
    .unwrap_err();
    assert_that!(err.kind()).is_equal_to(SourcesErrorKind::NotSources);
}

#[test]
fn from_zip_without_deck_loro_returns_missing_deck() {
    let err =
        SourceBundle::from_zip(&zip(&[("manifest.json", MANIFEST)]), MAX, crate::test_registry::shared()).unwrap_err();
    assert_that!(err.kind()).is_equal_to(SourcesErrorKind::MissingDeck);
}

#[test]
fn from_zip_deck_json_only_returns_missing_deck() {
    let err = SourceBundle::from_zip(
        &zip(&[("manifest.json", MANIFEST), ("deck.json", DECK_JSON)]),
        MAX,
        crate::test_registry::shared(),
    )
    .unwrap_err();
    assert_that!(err.kind()).is_equal_to(SourcesErrorKind::MissingDeck);
}

#[test]
fn from_zip_invalid_deck_loro_returns_replica_corrupted() {
    let err = SourceBundle::from_zip(
        &zip(&[("manifest.json", MANIFEST), ("deck.loro", b"pas loro")]),
        MAX,
        crate::test_registry::shared(),
    )
    .unwrap_err();
    assert_that!(err.kind()).is_equal_to(SourcesErrorKind::Replica(ReplicaErrorKind::Corrupted));
}

#[test]
fn from_zip_deck_loro_over_max_returns_replica_too_large() {
    let loro = deck_loro();
    let err = SourceBundle::from_zip(
        &zip(&[("manifest.json", MANIFEST), ("deck.loro", &loro)]),
        SourceLimits { replica_bytes: loro.len() - 1, ..MAX },
        crate::test_registry::shared(),
    )
    .unwrap_err();
    assert_that!(err.kind()).is_equal_to(SourcesErrorKind::Replica(ReplicaErrorKind::TooLarge));
}

#[test]
fn from_zip_hidden_font_name_returns_bad_name() {
    let loro = deck_loro();
    let entries: &[(&str, &[u8])] = &[("manifest.json", MANIFEST), ("deck.loro", &loro), ("fonts/.cache", b"x")];
    let err = SourceBundle::from_zip(&zip(entries), MAX, crate::test_registry::shared()).unwrap_err();
    assert_that!(err.kind()).is_equal_to(SourcesErrorKind::BadName);
}

#[test]
fn from_zip_unknown_entries_are_ignored() {
    let loro = deck_loro();
    let entries: &[(&str, &[u8])] = &[("manifest.json", MANIFEST), ("deck.loro", &loro), ("history.jsonl", b"{}")];
    assert_that!(SourceBundle::from_zip(&zip(entries), MAX, crate::test_registry::shared())).is_ok();
}

#[test]
fn to_zip_then_from_zip_returns_same_bundle() {
    let mut b = SourceBundle::new(roadmap(), crate::test_registry::shared()).unwrap();
    b.add_asset(b"png".to_vec());
    let (back, issues) = SourceBundle::from_zip(&b.to_zip().unwrap(), MAX, crate::test_registry::shared()).unwrap();
    assert_that!(issues).is_empty();
    assert_that!(back).is_equal_to(&b);
    assert_that!(back.replica().deck_uid()).is_equal_to(b.replica().deck_uid());
}

#[test]
fn to_zip_has_no_deck_json() {
    let zip = SourceBundle::new(roadmap(), crate::test_registry::shared()).unwrap().to_zip().unwrap();
    let za = zip::ZipArchive::new(Cursor::new(zip)).unwrap();
    assert_that!(za.file_names().any(|n| n.unwrap() == "deck.json")).is_false();
    assert_that!(za.file_names().any(|n| n.unwrap() == "deck.loro")).is_true();
}

#[test]
fn apply_then_undo_restores_view() {
    let deck = roadmap();
    let mut b = SourceBundle::new(deck.clone(), crate::test_registry::shared()).unwrap();
    let mut next = deck.clone();
    crate::test_registry::set_theme(&mut next, "b");
    b.apply(next, "Thème", None).unwrap();
    assert_that!(b.deck().themes.clone()).is_equal_to(crate::test_registry::theme_pins("b"));
    assert_that!(b.undo().unwrap()).is_true();
    assert_that!(b.deck()).is_equal_to(&deck);
}

#[test]
fn apply_silent_then_undo_returns_false() {
    let deck = roadmap();
    let mut b = SourceBundle::new(deck.clone(), crate::test_registry::shared()).unwrap();
    let mut next = deck;
    crate::test_registry::set_theme(&mut next, "b");
    b.apply_silent(next).unwrap();
    assert_that!(b.undo().unwrap()).is_false();
    assert_that!(b.deck().themes.clone()).is_equal_to(crate::test_registry::theme_pins("b"));
}

#[test]
fn undo_then_redo_restores_applied_view() {
    let deck = roadmap();
    let mut b = SourceBundle::new(deck.clone(), crate::test_registry::shared()).unwrap();
    let mut next = deck;
    crate::test_registry::set_theme(&mut next, "b");
    b.apply(next.clone(), "Thème", None).unwrap();
    b.undo().unwrap();
    assert_that!(b.redo().unwrap()).is_true();
    assert_that!(b.deck()).is_equal_to(&next);
}

#[test]
fn from_zip_assets_over_total_limit_returns_too_large() {
    let loro = deck_loro();
    let big = vec![1u8; 4096];
    let entries: &[(&str, &[u8])] =
        &[("manifest.json", MANIFEST), ("deck.loro", &loro), ("assets/aa", &big), ("assets/bb", &big)];
    let limits = SourceLimits { total_bytes: MANIFEST.len() + loro.len() + big.len() + 100, ..MAX };
    let err = SourceBundle::from_zip(&zip(entries), limits, crate::test_registry::shared()).unwrap_err();
    assert_that!(err.kind()).is_equal_to(SourcesErrorKind::TooLarge);
    let fr = oku_slides_i18n::Localizer::new(Some("fr"));
    assert_that!(oku_slides_i18n::Localize::localize(&err, &fr))
        .is_equal_to("Les sources de ce fichier sont trop volumineuses pour être ouvertes".to_owned());
}

#[test]
fn from_zip_assets_within_total_limit_are_read() {
    let loro = deck_loro();
    let big = vec![1u8; 4096];
    let entries: &[(&str, &[u8])] = &[("manifest.json", MANIFEST), ("deck.loro", &loro), ("assets/aa", &big)];
    let limits = SourceLimits { total_bytes: MANIFEST.len() + loro.len() + big.len(), ..MAX };
    let (b, _) = SourceBundle::from_zip(&zip(entries), limits, crate::test_registry::shared()).unwrap();
    assert_that!(b.assets.get("sha256:aa")).is_equal_to(Some(&big));
}

/// Bombe de décompression : quelques Kio compressés, 64 Mio une fois lus.
#[test]
fn from_zip_deflate_bomb_returns_too_large() {
    let zeros = vec![0u8; 64 << 20];
    let loro = deck_loro();
    let entries: &[(&str, &[u8])] = &[("manifest.json", MANIFEST), ("deck.loro", &loro), ("fonts/f.ttf", &zeros)];
    let bomb = zip(entries);
    assert_that!(bomb.len()).is_less_than(1 << 20);
    let err =
        SourceBundle::from_zip(&bomb, SourceLimits { total_bytes: 1 << 20, ..MAX }, crate::test_registry::shared())
            .unwrap_err();
    assert_that!(err.kind()).is_equal_to(SourcesErrorKind::TooLarge);
}

#[test]
fn sources_error_localizes_by_kind() {
    let err =
        SourceBundle::from_zip(&zip(&[("manifest.json", MANIFEST)]), MAX, crate::test_registry::shared()).unwrap_err();
    let fr = oku_slides_i18n::Localizer::new(Some("fr"));
    assert_that!(oku_slides_i18n::Localize::localize(&err, &fr))
        .is_equal_to("Le deck manque dans les sources".to_owned());
}

#[test]
fn sources_error_replica_localizes_as_replica_error() {
    let err = SourceBundle::from_zip(
        &zip(&[("manifest.json", MANIFEST), ("deck.loro", b"x")]),
        MAX,
        crate::test_registry::shared(),
    )
    .unwrap_err();
    let fr = oku_slides_i18n::Localizer::new(Some("fr"));
    let expected = oku_slides_i18n::Localize::localize(
        &DeckReplica::from_snapshot(b"x", MAX.replica_bytes, crate::test_registry::shared()).unwrap_err(),
        &fr,
    );
    assert_that!(oku_slides_i18n::Localize::localize(&err, &fr)).is_equal_to(expected);
}

#[test]
fn merge_unions_assets_and_keeps_our_font_on_name_clash() {
    let deck = roadmap();
    let mut a = SourceBundle::new(deck.clone(), crate::test_registry::shared()).unwrap();
    let snap = a.to_zip().unwrap();
    let mut b = SourceBundle::from_zip(&snap, MAX, crate::test_registry::shared()).unwrap().0;
    a.fonts.insert("f.ttf".into(), b"n\xc3\xb4tre".to_vec());
    b.fonts.insert("f.ttf".into(), b"sienne".to_vec());
    let id = b.add_asset(b"png".to_vec());
    a.merge(b).unwrap();
    assert_that!(a.assets.contains_key(&id)).is_true();
    assert_that!(a.fonts.get("f.ttf").map(Vec::as_slice)).is_equal_to(Some(&b"n\xc3\xb4tre"[..]));
}

#[test]
fn merge_unrelated_bundles_returns_replica_unrelated() {
    let mut a = SourceBundle::new(roadmap(), crate::test_registry::shared()).unwrap();
    let b = SourceBundle::new(roadmap(), crate::test_registry::shared()).unwrap();
    let err = a.merge(b).unwrap_err();
    assert_that!(err.kind()).is_equal_to(SourcesErrorKind::Replica(ReplicaErrorKind::Unrelated));
}

/// `roadmap` et, dans les blocs de `s-constat`, une carte `carte` titrée.
fn roadmap_with_card() -> Deck {
    let mut deck = roadmap();
    let mut card = crate::Element::new("carte", base::CARD);
    card.params.set("title", crate::ParamValue::Text("Titre".into()));
    let slot =
        crate::SlotRef { owner: crate::Target { slide: "s-constat".into(), element: None }, param: "blocks".into() };
    crate::apply_all(
        &mut deck,
        vec![crate::Op::AddElement { slot, index: None, defaults: false, element: card }],
        &crate::test_registry::registry(),
    )
    .unwrap();
    deck
}

fn with_op(deck: &Deck, op: crate::Op) -> Deck {
    let mut d = deck.clone();
    crate::apply_all(&mut d, vec![op], &crate::test_registry::registry()).unwrap();
    d
}

fn card() -> crate::Target {
    crate::Target { slide: "s-constat".into(), element: Some("carte".into()) }
}

/// Les problèmes de l'élément `element`.
fn ids_of(issues: &[Issue], element: &str) -> Vec<&'static str> {
    issues.iter().filter(|i| i.element.as_deref() == Some(element)).map(|i| i.message.id()).collect()
}

#[test]
fn merge_of_concurrent_set_kind_and_param_edit_returns_unknown_param() {
    let deck = roadmap_with_card();
    let zip = SourceBundle::new(deck.clone(), crate::test_registry::shared()).unwrap().to_zip().unwrap();
    let (mut a, _) = SourceBundle::from_zip(&zip, MAX, crate::test_registry::shared()).unwrap();
    let (mut b, _) = SourceBundle::from_zip(&zip, MAX, crate::test_registry::shared()).unwrap();
    a.apply(with_op(&deck, crate::Op::SetKind { target: card(), kind: base::TEXT.into() }), "A", None).unwrap();
    let edit = crate::Op::SetParam { target: card(), param: "title".into(), value: serde_json::json!("Révisé") };
    b.apply(with_op(&deck, edit), "B", None).unwrap();
    let (_, issues) = a.merge(b).unwrap();
    assert_that!(ids_of(&issues, "carte")).is_equal_to(vec!["issue-unknown-param"]);
}

#[test]
fn restore_of_a_version_with_an_unknown_param_returns_it() {
    let deck = roadmap_with_card();
    let mut b = SourceBundle::new(deck.clone(), crate::test_registry::shared()).unwrap();
    // `SetKind` garde le titre, inconnu du widget `text`.
    b.apply(with_op(&deck, crate::Op::SetKind { target: card(), kind: base::TEXT.into() }), "texte", None).unwrap();
    b.apply(deck.clone(), "carte", None).unwrap();
    let preview = b.history();
    let issues = b.restore(preview.deck_at(1).unwrap(), "restaurer").unwrap();
    assert_that!(ids_of(&issues, "carte")).is_equal_to(vec!["issue-unknown-param"]);
}

#[test]
fn restore_of_a_version_with_a_missing_asset_returns_it() {
    let deck = roadmap();
    let mut image = crate::Element::new("img", base::IMAGE);
    image.params.set("asset", crate::ParamValue::Text("sha256:00".into()));
    let slot =
        crate::SlotRef { owner: crate::Target { slide: "s-constat".into(), element: None }, param: "blocks".into() };
    let with_image = with_op(&deck, crate::Op::AddElement { slot, index: None, defaults: false, element: image });
    let mut b = SourceBundle::new(deck, crate::test_registry::shared()).unwrap();
    b.apply(with_image, "image", None).unwrap();
    let preview = b.history();
    let issues = b.restore(preview.deck_at(1).unwrap(), "restaurer").unwrap();
    assert_that!(ids_of(&issues, "img")).is_equal_to(vec!["issue-missing-asset"]);
}

/// Un paramètre `value` (option de graphique) relu après annuler s'écrit
/// comme la vue d'avant : mêmes clés, même ordre (le rendu hache ce JSON).
#[test]
fn undo_rereads_value_params_with_the_same_json_as_the_view() {
    let mut deck = bound_table_deck();
    let option: serde_json::Value =
        serde_json::from_str(r#"{"xAxis":{"type":"category"},"data":"d","series":[{"type":"bar"}]}"#).unwrap();
    let mut chart = crate::Element::new("g", base::CHART);
    chart.params.set("option", crate::ParamValue::Value(option));
    deck.slide_mut("s").unwrap().params.slot_mut("blocks").unwrap().push(chart);
    crate::canonicalize(&mut deck);
    let mut sources = SourceBundle::new(bound_table_deck(), crate::test_registry::shared()).unwrap();
    sources.apply(deck, "graphique", None).unwrap();
    let before = sources.deck().to_json().unwrap();
    let mut other = sources.deck().clone();
    crate::test_registry::set_theme(&mut other, "b");
    sources.apply(other, "thème", None).unwrap();
    sources.undo().unwrap();
    assert_that!(sources.deck().to_json().unwrap()).is_equal_to(before);
}

/// Un deck d'une slide `blank` portant une chaîne de `n` `base/stack` imbriqués.
fn stack_chain(n: usize) -> Deck {
    let mut tree = serde_json::json!({ "id": format!("c{}", n - 1), "kind": "base/stack" });
    for i in (0..n - 1).rev() {
        tree = serde_json::json!({ "id": format!("c{i}"), "kind": "base/stack", "params": { "children": [tree] } });
    }
    let deck =
        serde_json::json!({ "slides": [{ "id": "s", "kind": "essentiel/blank", "params": { "elements": [tree] } }] });
    serde_json::from_value(deck).unwrap_or_else(|e| panic!("deck de test : {e}"))
}

#[test]
fn new_with_elements_nested_too_deep_returns_too_deep() {
    let Err(err) = SourceBundle::new(stack_chain(20), crate::test_registry::shared()) else {
        panic!("un deck trop profond devait être refusé")
    };
    assert_that!(err.kind()).is_equal_to(SourcesErrorKind::TooDeep);
    let en = err.localize(oku_slides_i18n::english());
    assert_that!(en).is_equal_to("This deck nests elements too deeply".to_owned());
    let fr = err.localize(&oku_slides_i18n::Localizer::new(Some("fr")));
    assert_that!(fr).is_equal_to("Ce deck imbrique des éléments trop profondément".to_owned());
}

#[test]
fn new_with_elements_nested_to_the_slot_bound_opens() {
    let deck = stack_chain(MAX_SLOT_DEPTH);
    let bundle = SourceBundle::new(deck.clone(), crate::test_registry::shared()).unwrap();
    assert_that!(bundle.deck().slides[0].walk().count()).is_equal_to(MAX_SLOT_DEPTH);
}

/// A deck whose table `t` shows data `d`: rows `fr` and `de`, columns `pays` and `ventes`.
fn bound_table_deck() -> Deck {
    let mut deck =
        Deck::from_json(r#"{ "slides": [{ "id": "s", "kind": "essentiel/content", "params": { "blocks": [] } }] }"#)
            .unwrap();
    let ops: Vec<crate::Op> = serde_json::from_value(serde_json::json!([
        { "op": "add_data", "id": "d", "name": "ventes", "table": { "generation": "g1",
            "columns": [{ "id": "pays", "name": "Pays" }, { "id": "ventes", "name": "Ventes", "type": "number" }],
            "rows": [{ "id": "fr", "cells": ["FR", 1] }, { "id": "de", "cells": ["DE", 2] }] } },
        { "op": "add_element", "slot": { "owner": { "slide": "s" }, "param": "blocks" },
          "element": { "id": "t", "kind": "base/table", "params": { "data": { "data": "d" } } } }
    ]))
    .unwrap();
    crate::apply_all(&mut deck, ops, &crate::test_registry::registry()).unwrap();
    deck
}

fn set_cell(row: &str, n: f64) -> crate::Op {
    let change = oku_slides_data::TableOp::SetCell {
        row: row.into(),
        column: "ventes".into(),
        value: oku_slides_data::DataCell::Number(n),
    };
    crate::Op::EditData { data: oku_slides_data::DataId::try_from("d".to_owned()).unwrap(), change }
}

#[test]
fn concurrent_cell_edits_of_deck_data_both_survive_the_merge() {
    let zip = SourceBundle::new(bound_table_deck(), crate::test_registry::shared()).unwrap().to_zip().unwrap();
    let (mut a, _) = SourceBundle::from_zip(&zip, MAX, crate::test_registry::shared()).unwrap();
    let (mut b, _) = SourceBundle::from_zip(&zip, MAX, crate::test_registry::shared()).unwrap();
    let base = a.deck().clone();
    a.apply(with_op(&base, set_cell("fr", 7.0)), "A", None).unwrap();
    b.apply(with_op(&base, set_cell("de", 9.0)), "B", None).unwrap();
    a.merge(b).unwrap();
    let table = a.deck().data["d"].table().unwrap();
    let source = table.to_dataset(None, 0..10, 100).unwrap().source;
    assert_that!(serde_json::to_value(source).unwrap()).is_equal_to(serde_json::json!([
        ["Pays", "Ventes"],
        ["FR", 7.0],
        ["DE", 9.0]
    ]));
}

/// Le replica de `roadmap` dont la première slide porte une marque datée de 1 (1970).
fn deck_loro_with_an_old_mark() -> (Vec<u8>, loro::TreeID) {
    let r = DeckReplica::new(&roadmap(), crate::test_registry::shared()).unwrap();
    let doc = loro::LoroDoc::new();
    doc.import(&r.snapshot().unwrap()).unwrap();
    let Some(loro::ValueOrContainer::Container(loro::Container::Tree(tree))) = doc.get_map("deck").get("slides") else {
        panic!("arbre du deck attendu")
    };
    let slide = tree.roots()[0];
    tree.get_meta(slide).unwrap().insert("@deleted/7", 1_i64).unwrap();
    doc.commit();
    (doc.export(loro::ExportMode::Snapshot).unwrap(), slide)
}

fn deleted_in(bundle: &SourceBundle, node: loro::TreeID) -> bool {
    let doc = loro::LoroDoc::new();
    doc.import(&bundle.replica().snapshot().unwrap()).unwrap();
    let Some(loro::ValueOrContainer::Container(loro::Container::Tree(tree))) = doc.get_map("deck").get("slides") else {
        panic!("arbre du deck attendu")
    };
    tree.is_node_deleted(&node).unwrap()
}

#[test]
fn from_zip_compacts_a_node_marked_before_the_delay() {
    let (loro, slide) = deck_loro_with_an_old_mark();
    let bytes = zip(&[("manifest.json", MANIFEST), ("deck.loro", &loro)]);
    let limits = SourceLimits { compact_after_secs: 5 * 86_400, ..MAX };
    let (bundle, _) = SourceBundle::from_zip(&bytes, limits, crate::test_registry::shared()).unwrap();
    assert_that!(deleted_in(&bundle, slide)).is_true();
}

#[test]
fn from_zip_with_a_zero_delay_compacts_nothing() {
    let (loro, slide) = deck_loro_with_an_old_mark();
    let bytes = zip(&[("manifest.json", MANIFEST), ("deck.loro", &loro)]);
    let (bundle, _) = SourceBundle::from_zip(&bytes, MAX, crate::test_registry::shared()).unwrap();
    assert_that!(deleted_in(&bundle, slide)).is_false();
}

#[path = "sources_packs_tests.rs"]
mod packs;
#[path = "sources_themes_tests.rs"]
mod themes;

/// A known asset changes nothing: a map shared with a theme job is not copied (t-1388).
#[test]
fn add_asset_already_there_keeps_the_shared_map() {
    let mut b = SourceBundle::new(roadmap(), crate::test_registry::shared()).unwrap();
    b.add_asset(b"png".to_vec());
    let shared = Arc::clone(&b.assets);
    b.add_asset(b"png".to_vec());
    assert_that!(Arc::ptr_eq(&shared, &b.assets)).is_true();
}

/// A merge that brings no new asset keeps the shared map (t-1388).
#[test]
fn merge_without_new_assets_keeps_the_shared_map() {
    let mut b = SourceBundle::new(roadmap(), crate::test_registry::shared()).unwrap();
    b.add_asset(b"png".to_vec());
    let other = SourceBundle::from_zip(&b.to_zip().unwrap(), MAX, crate::test_registry::shared()).unwrap().0;
    let shared = Arc::clone(&b.assets);
    b.merge(other).unwrap();
    assert_that!(Arc::ptr_eq(&shared, &b.assets)).is_true();
}

/// `deck` with a bundle of four files whose text is `ch` repeated `len` times each.
fn with_sized_bundle(mut deck: Deck, ch: char, len: usize) -> Deck {
    deck.knowledge.clear();
    for n in 0..4u8 {
        let text: String = std::iter::repeat_n(ch, len).collect();
        let file = crate::KnowledgeFile { path: format!("/f{n}.md"), text };
        deck.knowledge.insert(format!("{n:032x}"), file);
    }
    deck
}

/// `deck` with a 1 MiB bundle: four files of 256 KiB of `fill`.
fn with_bundle(deck: Deck, fill: char) -> Deck {
    with_sized_bundle(deck, fill, 256 << 10)
}

fn titled(deck: &Deck, title: &str) -> Deck {
    let mut next = deck.clone();
    next.params.title = Some(title.to_owned());
    next
}

fn bundle_1mib() -> SourceBundle {
    SourceBundle::new(with_bundle(roadmap(), 'a'), crate::test_registry::shared()).unwrap()
}

#[test]
fn sources_deck_generation_changes_with_every_view_change() {
    let mut b = bundle_1mib();
    let first = b.deck_generation();
    assert_that!(b.deck_generation()).is_equal_to(first);
    b.apply(titled(b.deck(), "Edited"), "title", None).unwrap();
    let applied = b.deck_generation();
    assert_that!(applied).is_not_equal_to(first);
    assert_that!(b.undo().unwrap()).is_true();
    let undone = b.deck_generation();
    assert_that!(undone).is_not_equal_to(applied);
    assert_that!(b.redo().unwrap()).is_true();
    assert_that!(b.deck_generation()).is_not_equal_to(undone);
    b.apply_silent(titled(b.deck(), "Silent")).unwrap();
    assert_that!(b.deck_generation()).is_not_equal_to(applied);
    assert_that!(bundle_1mib().deck_generation()).is_not_equal_to(first);
}

#[test]
fn sources_slide_edit_keeps_bundle_and_generation() {
    let mut b = bundle_1mib();
    let generation = b.knowledge_generation();
    let next = titled(b.deck(), "Edited");
    b.apply(next.clone(), "title", None).unwrap();
    assert_that!(b.replica().deck().0).is_equal_to(&next);
    assert_that!(b.deck()).is_equal_to(&next);
    assert_that!(b.knowledge_generation()).is_equal_to(generation);
}

#[test]
fn sources_silent_slide_edit_keeps_bundle_and_generation() {
    let mut b = bundle_1mib();
    let generation = b.knowledge_generation();
    let next = titled(b.deck(), "Silent");
    b.apply_silent(next.clone()).unwrap();
    assert_that!(b.replica().deck().0).is_equal_to(&next);
    assert_that!(b.deck()).is_equal_to(&next);
    assert_that!(b.knowledge_generation()).is_equal_to(generation);
}

#[test]
fn sources_undo_of_slide_edit_keeps_generation() {
    let mut b = bundle_1mib();
    b.apply(titled(b.deck(), "Edited"), "title", None).unwrap();
    let generation = b.knowledge_generation();
    assert_that!(b.undo().unwrap()).is_true();
    assert_that!(b.knowledge_generation()).is_equal_to(generation);
}

#[test]
fn sources_knowledge_change_syncs_and_bumps_generation() {
    let mut b = bundle_1mib();
    let generation = b.knowledge_generation();
    let next = with_bundle(b.deck().clone(), 'b');
    b.apply(next.clone(), "knowledge", None).unwrap();
    assert_that!(b.replica().deck().0.knowledge).is_equal_to(&next.knowledge);
    assert_that!(b.knowledge_generation()).is_not_equal_to(generation);
}

#[test]
fn sources_silent_knowledge_change_syncs_and_bumps_generation() {
    let mut b = bundle_1mib();
    let generation = b.knowledge_generation();
    let next = with_bundle(b.deck().clone(), 'c');
    b.apply_silent(next.clone()).unwrap();
    assert_that!(b.replica().deck().0.knowledge).is_equal_to(&next.knowledge);
    assert_that!(b.knowledge_generation()).is_not_equal_to(generation);
}

/// `b` after an apply the replica refuses (a deck of another version) carrying the bundle `ch`.
/// The refusal is a real replica error, the cheapest one there is; it fails before any write.
fn after_refused_apply(ch: char) -> SourceBundle {
    let mut b = SourceBundle::new(with_sized_bundle(roadmap(), 'a', 64), crate::test_registry::shared()).unwrap();
    let mut refused = with_sized_bundle(b.deck().clone(), ch, 64);
    refused.version = crate::DECK_VERSION + 1;
    assert_that!(b.apply(refused, "refused", None)).is_err();
    b
}

#[test]
fn sources_failed_changed_apply_forces_changed_next_apply() {
    let b = after_refused_apply('b');
    let mut same = b.deck().clone();
    assert_that!(b.knowledge_sync(&mut same)).is_equal_to(KnowledgeSync::Changed);
}

#[test]
fn sources_failed_unchanged_apply_keeps_next_apply_unchanged() {
    let b = after_refused_apply('a');
    let mut same = b.deck().clone();
    assert_that!(b.knowledge_sync(&mut same)).is_equal_to(KnowledgeSync::Unchanged);
}

#[test]
fn sources_apply_after_failed_changed_apply_clears_the_flag() {
    let mut b = after_refused_apply('b');
    b.apply(titled(b.deck(), "Edited"), "title", None).unwrap();
    let mut same = b.deck().clone();
    assert_that!(b.knowledge_sync(&mut same)).is_equal_to(KnowledgeSync::Unchanged);
}

#[test]
fn sources_forced_changed_apply_of_an_equal_bundle_keeps_generation() {
    let mut b = after_refused_apply('b');
    let generation = b.knowledge_generation();
    b.apply(titled(b.deck(), "Edited"), "title", None).unwrap();
    assert_that!(b.knowledge_generation()).is_equal_to(generation);
}

/// A knowledge change refused midway (the title written, then slots too deep), then undo: the
/// view and the replica agree on the bundle, and the next change of it reaches the replica.
#[test]
fn sources_knowledge_change_failed_midway_then_undo_stays_consistent() {
    let bundle = |deck: &Deck, fill| with_sized_bundle(deck.clone(), fill, 64);
    let mut b = SourceBundle::new(bundle(&roadmap(), 'a'), crate::test_registry::shared()).unwrap();
    b.apply(bundle(b.deck(), 'b'), "b", None).unwrap();
    let mut refused = bundle(&titled(b.deck(), "Partial"), 'c');
    refused.slides.push(stack_chain(MAX_SLOT_DEPTH + 1).slides.remove(0));
    assert_that!(b.apply(refused, "refused", None)).is_err();
    assert_that!(b.undo().unwrap()).is_true();
    assert_that!(b.replica().deck().0).is_equal_to(b.deck());
    let next = bundle(&titled(b.deck(), "After"), 'd');
    b.apply(next.clone(), "d", None).unwrap();
    assert_that!(b.replica().deck().0.knowledge).is_equal_to(&next.knowledge);
    assert_that!(b.replica().deck().0).is_equal_to(b.deck());
}

#[test]
fn sources_generation_is_fresh_per_bundle() {
    let a = SourceBundle::new(roadmap(), crate::test_registry::shared()).unwrap();
    let b = SourceBundle::from_zip(&a.to_zip().unwrap(), MAX, crate::test_registry::shared()).unwrap().0;
    assert_that!(b.knowledge_generation()).is_not_equal_to(a.knowledge_generation());
}

#[derive(Debug, Clone, Copy)]
enum Replace {
    Undo,
    Redo,
    Merge,
    Restore,
}

#[rstest::rstest]
#[case::undo(Replace::Undo)]
#[case::redo(Replace::Redo)]
#[case::merge(Replace::Merge)]
#[case::restore(Replace::Restore)]
fn sources_undo_redo_merge_restore_bump_generation_on_knowledge_change(#[case] how: Replace) {
    let registry = crate::test_registry::shared;
    // Small files: undoing a 1 MiB text diff is slow in a debug build.
    let bundle = |deck: &Deck, fill| with_sized_bundle(deck.clone(), fill, 64);
    let mut b = SourceBundle::new(bundle(&roadmap(), 'a'), registry()).unwrap();
    b.apply(bundle(b.deck(), 'b'), "b", None).unwrap();
    b.apply(bundle(b.deck(), 'c'), "c", None).unwrap();
    if matches!(how, Replace::Redo) {
        assert_that!(b.undo().unwrap()).is_true();
    }
    let before = b.deck().knowledge.clone();
    let generation = b.knowledge_generation();
    match how {
        Replace::Undo => assert_that!(b.undo().unwrap()).is_true(),
        Replace::Redo => assert_that!(b.redo().unwrap()).is_true(),
        Replace::Merge => {
            let mut other = SourceBundle::from_zip(&b.to_zip().unwrap(), MAX, registry()).unwrap().0;
            other.apply(bundle(other.deck(), 'd'), "d", None).unwrap();
            b.merge(other).unwrap();
        }
        Replace::Restore => {
            let preview = b.history();
            b.restore(preview.deck_at(0).unwrap(), "restore").unwrap();
        }
    }
    assert_that!(b.deck().knowledge).is_not_equal_to(&before);
    assert_that!(b.replica().deck().0).is_equal_to(b.deck());
    assert_that!(b.knowledge_generation()).is_not_equal_to(generation);
}

#[test]
fn source_bundle_okf_bundle_holds_the_deck_texts_and_cited_assets() {
    let mut deck = roadmap();
    let mut b = SourceBundle::new(deck.clone(), crate::test_registry::shared()).unwrap();
    let png = b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR".to_vec();
    let id = b.add_asset(png.clone());
    let image = format!("/references/assets/{}.png", id.strip_prefix("sha256:").unwrap());
    let file = crate::KnowledgeFile { path: "/a.md".to_owned(), text: format!("![x]({image})") };
    deck.knowledge.insert(format!("{:032x}", 0), file.clone());
    b.apply(deck, "cite", None).unwrap();
    let bundle = b.okf_bundle().unwrap();
    let at = |path: &str| bundle.files.get(&crate::KnowledgePath::parse(path).unwrap()).cloned();
    assert_that!(at("/a.md")).is_equal_to(Some(file.text.into_bytes()));
    assert_that!(at(&image)).is_equal_to(Some(png));
    assert_that!(at("/index.md")).is_equal_to(Some(crate::ROOT_INDEX.as_bytes().to_vec()));
}

#[test]
fn validation_issues_unchanged_deck_has_no_image_issue() {
    let b = SourceBundle::new(roadmap(), crate::test_registry::shared()).unwrap();
    assert_that!(ids_of(&b.validation_issues(), "img")).is_empty();
}

#[test]
fn validation_issues_applied_image_without_its_asset_returns_it() {
    let deck = roadmap();
    let mut image = crate::Element::new("img", base::IMAGE);
    image.params.set("asset", crate::ParamValue::Text("sha256:00".into()));
    let slot =
        crate::SlotRef { owner: crate::Target { slide: "s-constat".into(), element: None }, param: "blocks".into() };
    let with_image = with_op(&deck, crate::Op::AddElement { slot, index: None, defaults: false, element: image });
    let mut b = SourceBundle::new(deck, crate::test_registry::shared()).unwrap();
    b.apply(with_image, "image", None).unwrap();
    assert_that!(ids_of(&b.validation_issues(), "img")).is_equal_to(vec!["issue-missing-asset"]);
}
