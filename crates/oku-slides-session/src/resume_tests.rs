use std::sync::Arc;

use speculoos::prelude::*;

use super::*;
use crate::PreviewSpan;
use crate::test_support::registry;
use crate::views::{PackMode, PileSection};
use oku_slides_core::{Deck, SourceBundle, SourceLimits};
use oku_slides_platform::storage::StorageErrorKind;

/// Réglages de test : 10 étapes d'annulation, sans auteur réglé.
fn defaults() -> DocDefaults {
    DocDefaults { undo_limit: 10, author: None, store_usage: true }
}

/// Limits of `n` bytes for `deck.loro` and for the other files together.
fn limits(n: usize) -> SourceLimits {
    SourceLimits { replica_bytes: n, total_bytes: n, compact_after_secs: 0 }
}

fn temp_dir() -> PathBuf {
    crate::test_support::fresh_dir("oku-slides-resume-").keep()
}

/// An empty base store in a fresh folder.
fn store() -> oku_slides_platform::bases::BaseStore {
    let storage = oku_slides_platform::storage::Storage::local().unwrap();
    oku_slides_platform::bases::BaseStore::new(storage, &temp_dir(), 1 << 30).unwrap()
}

fn resume() -> Resume {
    Resume::new(Storage::local().unwrap(), temp_dir())
}

fn deck() -> Deck {
    let mut deck = Deck::from_json(r#"{"slides":[]}"#).unwrap();
    crate::test_support::pin_builtin_theme(&mut deck, "papier");
    deck
}

fn document() -> Document {
    let mut sources = SourceBundle::new(deck(), registry()).unwrap();
    sources.add_asset(b"image".to_vec());
    sources.fonts.insert("Inter.ttf".into(), b"police".to_vec());
    let mut doc = Document::new(sources, Some(PathBuf::from("/tmp/essai.oku-slides.pdf")), &defaults());
    let mut next = doc.sources.deck().clone();
    crate::test_support::pin_builtin_theme(&mut next, "pro");
    doc.sources.apply(next, "Thème", None).unwrap();
    doc.dirty = true;
    doc.saved_hash = Some("sha256:00".into());
    doc
}

#[test]
fn write_snapshot_then_read_doc_round_trips_sources_uid_and_meta() {
    let r = resume();
    let doc = document();
    r.write_snapshot(DECK_DIR, &DocSnapshot::of(&doc, &mut Vec::new()).unwrap()).unwrap();
    let back = r.read_doc(DECK_DIR, &defaults(), &mut ReadBudget::new(limits(1 << 24)), &registry(), &store()).unwrap();
    assert_that!(back.sources).is_equal_to(&doc.sources);
    assert_that!(back.sources.replica().deck_uid()).is_equal_to(doc.sources.replica().deck_uid());
    assert_that!(back.path).is_equal_to(&doc.path);
    assert_that!(back.dirty).is_true();
    assert_that!(back.saved_hash).is_equal_to(&doc.saved_hash);
    std::fs::remove_dir_all(&r.dir).ok();
}

#[test]
fn write_snapshot_removes_orphan_assets() {
    let r = resume();
    let mut doc = document();
    r.write_snapshot(DECK_DIR, &DocSnapshot::of(&doc, &mut Vec::new()).unwrap()).unwrap();
    std::sync::Arc::make_mut(&mut doc.sources.assets).clear();
    r.write_snapshot(DECK_DIR, &DocSnapshot::of(&doc, &mut Vec::new()).unwrap()).unwrap();
    assert_that!(
        r.read_doc(DECK_DIR, &defaults(), &mut ReadBudget::new(limits(1 << 24)), &registry(), &store())
            .unwrap()
            .sources
            .assets
            .len()
    )
    .is_equal_to(0);
    std::fs::remove_dir_all(&r.dir).ok();
}

#[test]
fn with_blobs_new_usage_record_keeps_the_blobs_and_makes_a_new_ledger() {
    let mut doc = document();
    let (mut blobs, mut usage) = (Vec::new(), Vec::new());
    let first = DocSnapshot::with_blobs(&doc, &doc.sources, &mut blobs, &mut usage).unwrap();
    doc.sources.usage.insert(crate::deck_usage::deck_usage_tests::record(1));
    let second = DocSnapshot::with_blobs(&doc, &doc.sources, &mut blobs, &mut usage).unwrap();
    assert_that!(Arc::ptr_eq(first.blobs(), second.blobs())).is_true();
    assert_that!(Arc::ptr_eq(first.usage_arc(), second.usage_arc())).is_false();
    assert_that!(second.usage_arc().len()).is_equal_to(1);
}

#[test]
fn with_blobs_same_ledger_reuses_its_arc() {
    let mut doc = document();
    doc.sources.usage.insert(crate::deck_usage::deck_usage_tests::record(1));
    let (mut blobs, mut usage) = (Vec::new(), Vec::new());
    let first = DocSnapshot::with_blobs(&doc, &doc.sources, &mut blobs, &mut usage).unwrap();
    let second = DocSnapshot::with_blobs(&doc, &doc.sources, &mut blobs, &mut usage).unwrap();
    assert_that!(Arc::ptr_eq(first.usage_arc(), second.usage_arc())).is_true();
}

#[test]
fn write_usage_then_read_doc_keeps_usage_and_its_flag() {
    let r = resume();
    let mut doc = document();
    doc.sources.usage.insert(crate::deck_usage::deck_usage_tests::record(1));
    doc.usage_unsaved = true;
    r.write_snapshot(DECK_DIR, &DocSnapshot::of(&doc, &mut Vec::new()).unwrap()).unwrap();
    r.write_usage(DECK_DIR, &doc.sources.usage).unwrap();
    let back = r.read_doc(DECK_DIR, &defaults(), &mut ReadBudget::new(limits(1 << 24)), &registry(), &store()).unwrap();
    assert_that!(back.sources.usage).is_equal_to(&doc.sources.usage);
    assert_that!(back.usage_unsaved).is_true();
    std::fs::remove_dir_all(&r.dir).ok();
}

#[test]
fn write_usage_empty_ledger_removes_usage_file() {
    let r = resume();
    let mut doc = document();
    doc.sources.usage.insert(crate::deck_usage::deck_usage_tests::record(1));
    r.write_snapshot(DECK_DIR, &DocSnapshot::of(&doc, &mut Vec::new()).unwrap()).unwrap();
    r.write_usage(DECK_DIR, &doc.sources.usage).unwrap();
    let file = r.dir.join(DECK_DIR).join(oku_slides_core::USAGE_FILE);
    assert_that!(file.exists()).is_true();
    r.write_usage(DECK_DIR, &oku_slides_core::UsageLedger::default()).unwrap();
    assert_that!(file.exists()).is_false();
    std::fs::remove_dir_all(&r.dir).ok();
}

#[test]
fn read_doc_bad_usage_line_is_set_aside_and_the_doc_opens() {
    let r = resume();
    let doc = document();
    r.write_snapshot(DECK_DIR, &DocSnapshot::of(&doc, &mut Vec::new()).unwrap()).unwrap();
    std::fs::write(r.dir.join(DECK_DIR).join(oku_slides_core::USAGE_FILE), b"{not json}\n").unwrap();
    let back = r.read_doc(DECK_DIR, &defaults(), &mut ReadBudget::new(limits(1 << 24)), &registry(), &store()).unwrap();
    assert_that!(back.sources.usage.is_empty()).is_true();
    std::fs::remove_dir_all(&r.dir).ok();
}

/// Un `deck.loro` abîmé rend le document illisible (l'onglet est mis de côté).
#[test]
fn read_doc_with_corrupt_deck_loro_returns_error() {
    let r = resume();
    r.write_snapshot(DECK_DIR, &DocSnapshot::of(&document(), &mut Vec::new()).unwrap()).unwrap();
    std::fs::write(r.dir.join(DECK_DIR).join("deck.loro"), b"illisible").unwrap();
    assert_that!(
        r.read_doc(DECK_DIR, &defaults(), &mut ReadBudget::new(limits(1 << 24)), &registry(), &store()).is_err()
    )
    .is_true();
    std::fs::remove_dir_all(&r.dir).ok();
}

/// Un replica sans `meta.format` (v7) est refusé, pas relu sans éléments.
#[test]
fn read_doc_of_a_replica_without_format_returns_unsupported_version() {
    let r = resume();
    let mut with_slides = document();
    let mut roadmap = Deck::from_json(include_str!("../../../fixtures/roadmap.json")).unwrap();
    roadmap.theme = with_slides.sources.deck().theme.clone();
    with_slides.sources.apply(roadmap, "Slides", None).unwrap();
    r.write_snapshot(DECK_DIR, &DocSnapshot::of(&with_slides, &mut Vec::new()).unwrap()).unwrap();
    let path = r.dir.join(DECK_DIR).join("deck.loro");
    let doc = loro::LoroDoc::new();
    doc.import(&std::fs::read(&path).unwrap()).unwrap();
    doc.get_map("meta").delete("format").unwrap();
    doc.commit();
    std::fs::write(&path, doc.export(loro::ExportMode::Snapshot).unwrap()).unwrap();
    let err = r
        .read_doc(DECK_DIR, &defaults(), &mut ReadBudget::new(limits(1 << 24)), &registry(), &store())
        .err()
        .expect("replica v7 refusé");
    assert_that!(oku_slides_platform::errors::one_line(&err)).contains("unsupported replica format");
    std::fs::remove_dir_all(&r.dir).ok();
}

/// Un replica au format 2 (deck en arbres par slide) est refusé.
#[test]
fn read_doc_of_a_format_2_replica_returns_unsupported_version() {
    let r = resume();
    let mut with_slides = document();
    let mut roadmap = Deck::from_json(include_str!("../../../fixtures/roadmap.json")).unwrap();
    roadmap.theme = with_slides.sources.deck().theme.clone();
    with_slides.sources.apply(roadmap, "Slides", None).unwrap();
    r.write_snapshot(DECK_DIR, &DocSnapshot::of(&with_slides, &mut Vec::new()).unwrap()).unwrap();
    let path = r.dir.join(DECK_DIR).join("deck.loro");
    let doc = loro::LoroDoc::new();
    doc.import(&std::fs::read(&path).unwrap()).unwrap();
    doc.get_map("meta").insert("format", 2_i64).unwrap();
    doc.commit();
    std::fs::write(&path, doc.export(loro::ExportMode::Snapshot).unwrap()).unwrap();
    let err = r
        .read_doc(DECK_DIR, &defaults(), &mut ReadBudget::new(limits(1 << 24)), &registry(), &store())
        .err()
        .expect("replica format 2 refusé");
    assert_that!(oku_slides_platform::errors::one_line(&err)).contains("unsupported replica format");
    std::fs::remove_dir_all(&r.dir).ok();
}

/// Un replica au format 3 (marques non datées) est refusé.
#[test]
fn read_doc_of_a_format_3_replica_returns_unsupported_version() {
    let r = resume();
    let mut with_slides = document();
    let mut roadmap = Deck::from_json(include_str!("../../../fixtures/roadmap.json")).unwrap();
    roadmap.theme = with_slides.sources.deck().theme.clone();
    with_slides.sources.apply(roadmap, "Slides", None).unwrap();
    r.write_snapshot(DECK_DIR, &DocSnapshot::of(&with_slides, &mut Vec::new()).unwrap()).unwrap();
    let path = r.dir.join(DECK_DIR).join("deck.loro");
    let doc = loro::LoroDoc::new();
    doc.import(&std::fs::read(&path).unwrap()).unwrap();
    doc.get_map("meta").insert("format", 3_i64).unwrap();
    doc.commit();
    std::fs::write(&path, doc.export(loro::ExportMode::Snapshot).unwrap()).unwrap();
    let err = r
        .read_doc(DECK_DIR, &defaults(), &mut ReadBudget::new(limits(1 << 24)), &registry(), &store())
        .err()
        .expect("replica format 3 refusé");
    assert_that!(oku_slides_platform::errors::one_line(&err)).contains("unsupported replica format");
    std::fs::remove_dir_all(&r.dir).ok();
}

/// Un `deck.loro` au-delà du maximum n'est pas relu.
#[test]
fn read_doc_with_deck_loro_over_the_maximum_returns_error() {
    let r = resume();
    r.write_snapshot(DECK_DIR, &DocSnapshot::of(&document(), &mut Vec::new()).unwrap()).unwrap();
    assert_that!(r.read_doc(DECK_DIR, &defaults(), &mut ReadBudget::new(limits(16)), &registry(), &store()).is_err())
        .is_true();
    std::fs::remove_dir_all(&r.dir).ok();
}

#[test]
fn read_state_missing_returns_none() {
    let r = resume();
    assert_that!(r.read_state().unwrap()).is_none();
    std::fs::remove_dir_all(&r.dir).ok();
}

#[test]
fn write_state_then_read_state_round_trips_mode_and_ui() {
    let r = resume();
    let v = crate::test_support::builtin(crate::pack::ESSENTIEL_PACK).version.clone();
    let edit = PackMode {
        pack: crate::ESSENTIEL_PACK,
        name: "Essentiel".into(),
        kind: oku_slides_core::PackKind::Layouts,
        builtin: true,
        base: v.clone(),
        parent: Some(v),
        session_version: None,
        deck_only: false,
        created_empty: None,
    };
    let ui = UiState {
        slide: Some("s-1".into()),
        ghosts: true,
        pile: Some(200),
        notes: Some(520),
        widget: Some("kpi".into()),
        code: true,
        preview_span: PreviewSpan::Third,
        folded: vec![PileSection::Layouts],
        inspector: true,
        data_pane: true,
        data_height: Some(280),
    };
    r.write_state(&State {
        version: VERSION,
        mode: SavedMode::Pack(super::pack::SavedPack::new(edit, None)),
        ui: ui.clone(),
        help_theme: None,
        theme_edit: None,
        draft_tokens: None,
    })
    .unwrap();
    let back = r.read_state().unwrap().unwrap();
    assert_that!(matches!(back.mode, SavedMode::Pack(ref m) if m.edit.pack == crate::ESSENTIEL_PACK)).is_true();
    assert_that!(back.ui).is_equal_to(ui);
    std::fs::remove_dir_all(&r.dir).ok();
}

/// A `state.json` written before the ghosts and columns, with the `grid` removed by t-1283, reads back
/// with ghosts hidden and default widths.
#[test]
fn read_state_without_ghosts_columns_or_tabs_returns_defaults() {
    let r = resume();
    std::fs::create_dir_all(&r.dir).unwrap();
    let state = format!(r#"{{"version":{VERSION},"mode":"deck","ui":{{"slide":"s-1","grid":false}}}}"#);
    std::fs::write(r.dir.join("state.json"), state).unwrap();
    let back = r.read_state().unwrap().unwrap();
    assert_that!(back.ui).is_equal_to(UiState {
        slide: Some("s-1".into()),
        ghosts: false,
        pile: None,
        notes: None,
        widget: None,
        code: false,
        preview_span: PreviewSpan::Full,
        folded: Vec::new(),
        inspector: false,
        data_pane: false,
        data_height: None,
    });
    std::fs::remove_dir_all(&r.dir).ok();
}

/// File layer: a `state.json` written before t-526 (board, code place and height) or t-1419
/// (code width) reads back on resume, those fields ignored (the serde layer: `views_tests`).
#[test]
fn read_state_with_the_removed_board_and_code_place_keeps_the_rest() {
    let data = crate::test_support::fresh_dir("oku-slides-resume-");
    let r = Resume::new(Storage::local().unwrap(), data.path().to_path_buf());
    let ui = r#"{"slide":"s-1","code":true,"code_place":"right","code_height":480,"code_width":640,"board":true}"#;
    let state = format!(r#"{{"version":{VERSION},"mode":"deck","ui":{ui}}}"#);
    std::fs::write(r.dir.join("state.json"), state).unwrap();
    let back = r.read_state().unwrap().unwrap();
    assert_that!(back.ui).is_equal_to(UiState { slide: Some("s-1".into()), code: true, ..UiState::default() });
}

/// Couche fichier : un `state.json` écrit avant t-541 (cas d'exemple courant de chaque widget)
/// se relit par la reprise, `case` ignoré (la couche serde : `views_tests`).
#[test]
fn read_state_with_the_removed_current_cases_keeps_the_rest() {
    let data = crate::test_support::fresh_dir("oku-slides-resume-");
    let r = Resume::new(Storage::local().unwrap(), data.path().to_path_buf());
    let ui = r#"{"slide":"s-1","widgets":["kpi"],"widget":"kpi","case":{"kpi":"Long"}}"#;
    let state = format!(r#"{{"version":{VERSION},"mode":"deck","ui":{ui}}}"#);
    std::fs::write(r.dir.join("state.json"), state).unwrap();
    let back = r.read_state().unwrap().unwrap();
    assert_that!(back.ui).is_equal_to(UiState {
        slide: Some("s-1".into()),
        widget: Some("kpi".into()),
        ..UiState::default()
    });
}

#[test]
fn read_state_unknown_version_returns_error() {
    let r = resume();
    std::fs::create_dir_all(&r.dir).unwrap();
    std::fs::write(r.dir.join("state.json"), br#"{"version":99,"mode":"deck"}"#).unwrap();
    assert_that!(matches!(r.read_state(), Err(ResumeError::Version { version: 99, .. }))).is_true();
    std::fs::remove_dir_all(&r.dir).ok();
}

/// Un `state.json` valide mais démesuré n'est pas lu en entier : illisible.
#[test]
fn read_state_oversized_returns_access_error_too_large() {
    let r = resume();
    let mut bytes = br#"{"version":1,"mode":"deck"}"#.to_vec();
    bytes.resize(usize::try_from(MAX_JSON_BYTES).unwrap() + 1, b' ');
    std::fs::create_dir_all(&r.dir).unwrap();
    std::fs::write(r.dir.join("state.json"), bytes).unwrap();
    let err = r.read_state().unwrap_err();
    let too_large = matches!(&err, ResumeError::Access { source, .. } if source.kind() == StorageErrorKind::TooLarge);
    assert_that!(too_large).is_true();
    std::fs::remove_dir_all(&r.dir).ok();
}

#[test]
fn read_state_future_version_with_other_shape_returns_version_error() {
    let r = resume();
    std::fs::create_dir_all(&r.dir).unwrap();
    let future = EDITOR_STATE_VERSION + 1;
    std::fs::write(r.dir.join("state.json"), format!(r#"{{"version":{future},"mode":{{"nouveau":1}}}}"#)).unwrap();
    assert_that!(matches!(r.read_state(), Err(ResumeError::Version { version, .. }) if version == future)).is_true();
    std::fs::remove_dir_all(&r.dir).ok();
}

#[test]
fn write_snapshot_font_changed_under_same_name_reads_new_bytes() {
    let r = resume();
    let mut doc = document();
    r.write_snapshot(DECK_DIR, &DocSnapshot::of(&doc, &mut Vec::new()).unwrap()).unwrap();
    doc.sources.fonts.insert("Inter.ttf".into(), b"nouvelle police".to_vec());
    r.write_snapshot(DECK_DIR, &DocSnapshot::of(&doc, &mut Vec::new()).unwrap()).unwrap();
    let back = r.read_doc(DECK_DIR, &defaults(), &mut ReadBudget::new(limits(1 << 24)), &registry(), &store()).unwrap();
    assert_that!(back.sources.fonts.get("Inter.ttf").cloned()).is_equal_to(Some(b"nouvelle police".to_vec()));
    let fonts_dir = r.dir.join(DECK_DIR).join("fonts");
    assert_that!(std::fs::read_dir(&fonts_dir).unwrap().count()).is_equal_to(1);
    std::fs::remove_dir_all(&r.dir).ok();
}

/// t-1109 : le parent du dossier de reprise est un dossier neuf du test, jamais `$TMPDIR`
/// (un `x` laissé là par un autre outil faisait échouer le test).
#[test]
fn write_snapshot_unsafe_names_writes_nothing_outside_dir() {
    let parent = crate::test_support::fresh_dir("oku-slides-resume-parent-");
    let r = Resume::new(Storage::local().unwrap(), parent.path().join("resume"));
    let mut doc = document();
    std::sync::Arc::make_mut(&mut doc.sources.assets).insert("sha256:../x".into(), b"evil".to_vec());
    doc.sources.fonts.insert("../evil.ttf".into(), b"evil".to_vec());
    doc.sources.fonts.insert(".hidden.ttf".into(), b"evil".to_vec());
    r.write_snapshot(DECK_DIR, &DocSnapshot::of(&doc, &mut Vec::new()).unwrap()).unwrap();
    assert_that!(r.dir.join(DECK_DIR).join("assets").join("x").exists()).is_false();
    assert_that!(r.dir.join(DECK_DIR).join("x").exists()).is_false();
    assert_that!(parent.path().join("x").exists()).is_false();
    assert_that!(r.dir.join(DECK_DIR).join("fonts").join("evil.ttf").exists()).is_false();
    assert_that!(r.dir.join(DECK_DIR).join("evil.ttf").exists()).is_false();
    assert_that!(parent.path().join("evil.ttf").exists()).is_false();
    let back = r.read_doc(DECK_DIR, &defaults(), &mut ReadBudget::new(limits(1 << 24)), &registry(), &store()).unwrap();
    assert_that!(back.sources.assets.contains_key("sha256:../x")).is_false();
    assert_that!(back.sources.fonts.contains_key("evil.ttf")).is_false();
    assert_that!(back.sources.fonts.contains_key(".hidden.ttf")).is_false();
}

#[test]
fn read_doc_with_stored_path_not_oku_slides_drops_path() {
    let r = resume();
    let mut doc = document();
    doc.path = Some(PathBuf::from("/tmp/notes.txt"));
    r.write_snapshot(DECK_DIR, &DocSnapshot::of(&doc, &mut Vec::new()).unwrap()).unwrap();
    assert_that!(
        r.read_doc(DECK_DIR, &defaults(), &mut ReadBudget::new(limits(1 << 24)), &registry(), &store()).unwrap().path
    )
    .is_none();
    std::fs::remove_dir_all(&r.dir).ok();
}

#[test]
fn read_doc_with_stored_relative_path_drops_path() {
    let r = resume();
    let mut doc = document();
    doc.path = Some(PathBuf::from("essai.oku-slides.pdf"));
    r.write_snapshot(DECK_DIR, &DocSnapshot::of(&doc, &mut Vec::new()).unwrap()).unwrap();
    assert_that!(
        r.read_doc(DECK_DIR, &defaults(), &mut ReadBudget::new(limits(1 << 24)), &registry(), &store()).unwrap().path
    )
    .is_none();
    std::fs::remove_dir_all(&r.dir).ok();
}

#[test]
fn write_snapshot_then_read_doc_keeps_the_blank_flag() {
    let r = resume();
    let mut doc = document();
    doc.blank = true;
    r.write_snapshot(DECK_DIR, &DocSnapshot::of(&doc, &mut Vec::new()).unwrap()).unwrap();
    assert_that!(
        r.read_doc(DECK_DIR, &defaults(), &mut ReadBudget::new(limits(1 << 24)), &registry(), &store()).unwrap().blank
    )
    .is_true();
    std::fs::remove_dir_all(&r.dir).ok();
}

#[test]
fn write_snapshot_then_read_doc_keeps_a_non_blank_flag() {
    let r = resume();
    let doc = document();
    assert_that!(doc.blank).is_false();
    r.write_snapshot(DECK_DIR, &DocSnapshot::of(&doc, &mut Vec::new()).unwrap()).unwrap();
    assert_that!(
        r.read_doc(DECK_DIR, &defaults(), &mut ReadBudget::new(limits(1 << 24)), &registry(), &store()).unwrap().blank
    )
    .is_false();
    std::fs::remove_dir_all(&r.dir).ok();
}

fn names(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| (*s).to_owned()).collect()
}

/// t-143 : au-delà de `keep`, les plus anciens partent ; l'ordre est celui
/// de l'horodatage puis du suffixe, en nombres (pas alphabétique).
#[test]
fn failed_to_prune_beyond_keep_returns_the_oldest_in_numeric_order() {
    let found = names(&[
        "resume.failed-100",
        "resume.failed-99",
        "resume.failed-100-2",
        "resume.failed-100-10",
        "resume.failed-1000",
    ]);
    let gone = failed_to_prune(&found, |b| b == "resume", 2);
    assert_that!(gone).is_equal_to(names(&["resume.failed-99", "resume.failed-100", "resume.failed-100-2"]));
}

#[test]
fn failed_to_prune_within_keep_returns_nothing() {
    let found = names(&["resume.failed-1", "resume.failed-2"]);
    assert_that!(failed_to_prune(&found, |b| b == "resume", 3)).is_empty();
}

/// Seuls les dossiers au motif exact sont candidats : jamais un nom voisin.
#[test]
fn failed_to_prune_ignores_names_outside_the_pattern() {
    let found = names(&[
        "resume",
        "resume.failed-",
        "resume.failed-12x",
        "resume.failed-1-",
        "resume.failed-1-2-3",
        "autre.failed-5",
        "resume.failed-7",
    ]);
    assert_that!(failed_to_prune(&found, |b| b == "resume", 0)).is_equal_to(names(&["resume.failed-7"]));
}

/// Onglets : un seul ensemble, tous identifiants confondus.
#[test]
fn failed_to_prune_across_tab_folders_keeps_the_most_recent_overall() {
    let found = names(&["t-1.failed-10", "t-2.failed-30", "t-3.failed-20", "t-2", "t-x.failed-40"]);
    let is_tab = |b: &str| b.strip_prefix("t-").is_some_and(|n| !n.is_empty() && n.bytes().all(|c| c.is_ascii_digit()));
    assert_that!(failed_to_prune(&found, is_tab, 2)).is_equal_to(names(&["t-1.failed-10"]));
}

/// t-224 : l'agent modifie la session directement (`Session::apply`), sans
/// passer par `handle` : l'op doit être écrite pour la reprise.
#[test]
fn apply_without_handle_writes_the_op_for_resume() {
    let dir = temp_dir();
    let mut s = crate::test_support::session();
    assert_that!(s.resume(dir.clone())).is_true();
    s.apply("Thème", vec![crate::test_support::set_theme_op("pro")], None).unwrap();
    s.flush_resume();
    let mut back = crate::test_support::session();
    assert_that!(back.resume(dir.clone())).is_true();
    assert_that!(back.deck().theme.as_ref().and_then(crate::test_support::theme_name)).is_equal_to(Some("pro"));
    std::fs::remove_dir_all(&dir).ok();
}

/// t-224 : `Session::new_deck` appelé directement (sans `handle`) doit lui
/// aussi être écrit : la reprise retrouve un deck vierge.
#[test]
fn new_deck_without_handle_resumes_to_a_blank_deck() {
    let dir = temp_dir();
    let mut s = crate::test_support::session();
    assert_that!(s.resume(dir.clone())).is_true();
    s.new_deck().unwrap();
    s.flush_resume();
    let mut back = crate::test_support::session();
    assert_that!(back.resume(dir.clone())).is_true();
    assert_that!(back.tab_info().pristine).is_true();
    std::fs::remove_dir_all(&dir).ok();
}

/// Un pack de l'utilisateur, avec ses fichiers `widgets`.
fn pack_files(name: &str, widgets: &[(&str, &str)]) -> oku_slides_core::PackFiles {
    let m = crate::test_support::manifest(uuid::Uuid::new_v4(), name, None, "2026-10-01T10:00:00Z");
    m.to_files(oku_slides_core::PackKind::Widgets, crate::test_support::widget_files(widgets)).unwrap()
}

/// Les fichiers `<hex>.*.typ` de `packs`.
fn widget_files_of(packs: &std::path::Path, hex: &str) -> Vec<String> {
    let prefix = format!("{hex}.");
    std::fs::read_dir(packs)
        .unwrap()
        .filter_map(|e| e.ok()?.file_name().into_string().ok())
        .filter(|n| n.starts_with(&prefix) && std::path::Path::new(n).extension().is_some_and(|e| e == "typ"))
        .collect()
}

#[test]
fn write_snapshot_then_read_doc_keeps_the_packs_and_their_widgets() {
    let r = resume();
    let mut doc = document();
    let with = doc.sources.add_pack(pack_files("Avec", &[("kpi", "K"), ("_commun", "C")]));
    let without = doc.sources.add_pack(pack_files("Sans", &[]));
    r.write_snapshot(DECK_DIR, &DocSnapshot::of(&doc, &mut Vec::new()).unwrap()).unwrap();
    let packs = r.dir.join(DECK_DIR).join("packs");
    assert_that!(packs.join(format!("{}.kpi.typ", with.hex())).exists()).is_true();
    assert_that!(packs.join(format!("{}._commun.typ", with.hex())).exists()).is_true();
    assert_that!(widget_files_of(&packs, without.hex())).is_empty();
    let back = r.read_doc(DECK_DIR, &defaults(), &mut ReadBudget::new(limits(1 << 24)), &registry(), &store()).unwrap();
    assert_that!(back.sources.packs == doc.sources.packs).is_true();
    std::fs::remove_dir_all(&r.dir).ok();
}

#[test]
fn read_doc_ignores_a_pack_whose_content_differs_from_its_name() {
    let r = resume();
    let mut doc = document();
    let v = doc.sources.add_pack(pack_files("Avec", &[("kpi", "K")]));
    r.write_snapshot(DECK_DIR, &DocSnapshot::of(&doc, &mut Vec::new()).unwrap()).unwrap();
    let typ = r.dir.join(DECK_DIR).join("packs").join(format!("{}.kpi.typ", v.hex()));
    std::fs::write(&typ, "autre").unwrap();
    let back = r.read_doc(DECK_DIR, &defaults(), &mut ReadBudget::new(limits(1 << 24)), &registry(), &store()).unwrap();
    assert_that!(back.sources.packs.is_empty()).is_true();
    std::fs::remove_dir_all(&r.dir).ok();
}

#[test]
fn write_snapshot_removes_orphan_packs() {
    let r = resume();
    let mut doc = document();
    let v = doc.sources.add_pack(pack_files("Avec", &[("kpi", "K")]));
    r.write_snapshot(DECK_DIR, &DocSnapshot::of(&doc, &mut Vec::new()).unwrap()).unwrap();
    doc.sources.packs.clear();
    r.write_snapshot(DECK_DIR, &DocSnapshot::of(&doc, &mut Vec::new()).unwrap()).unwrap();
    let packs = r.dir.join(DECK_DIR).join("packs");
    assert_that!(packs.join(format!("{}.json", v.hex())).exists()).is_false();
    assert_that!(packs.join(format!("{}.kpi.typ", v.hex())).exists()).is_false();
    std::fs::remove_dir_all(&r.dir).ok();
}

/// Une version de thème de test : un `theme.json` sans widget.
fn theme_files(name: &str) -> PackFiles {
    let manifest = serde_json::json!({ "id": uuid::Uuid::from_u128(0x554).to_string(), "name": name, "tokens": {} });
    let kind = oku_slides_core::PackKind::Widgets;
    PackFiles::new(kind, manifest.as_object().cloned().unwrap(), std::collections::BTreeMap::new())
}

#[test]
fn write_snapshot_then_read_doc_keeps_the_themes() {
    let r = resume();
    let mut doc = document();
    let v = doc.sources.add_theme(theme_files("T"));
    r.write_snapshot(DECK_DIR, &DocSnapshot::of(&doc, &mut Vec::new()).unwrap()).unwrap();
    assert_that!(r.dir.join(DECK_DIR).join("themes").join(format!("{}.json", v.hex())).exists()).is_true();
    let back = r.read_doc(DECK_DIR, &defaults(), &mut ReadBudget::new(limits(1 << 24)), &registry(), &store()).unwrap();
    assert_that!(back.sources.themes == doc.sources.themes).is_true();
    std::fs::remove_dir_all(&r.dir).ok();
}

#[test]
fn read_doc_ignores_a_theme_whose_content_differs_from_its_name() {
    let r = resume();
    let mut doc = document();
    let v = doc.sources.add_theme(theme_files("T"));
    r.write_snapshot(DECK_DIR, &DocSnapshot::of(&doc, &mut Vec::new()).unwrap()).unwrap();
    std::fs::write(r.dir.join(DECK_DIR).join("themes").join(format!("{}.json", v.hex())), r#"{"name":"autre"}"#)
        .unwrap();
    let back = r.read_doc(DECK_DIR, &defaults(), &mut ReadBudget::new(limits(1 << 24)), &registry(), &store()).unwrap();
    assert_that!(back.sources.themes.is_empty()).is_true();
    std::fs::remove_dir_all(&r.dir).ok();
}

#[test]
fn write_snapshot_removes_orphan_themes() {
    let r = resume();
    let mut doc = document();
    let v = doc.sources.add_theme(theme_files("T"));
    r.write_snapshot(DECK_DIR, &DocSnapshot::of(&doc, &mut Vec::new()).unwrap()).unwrap();
    doc.sources.themes.clear();
    r.write_snapshot(DECK_DIR, &DocSnapshot::of(&doc, &mut Vec::new()).unwrap()).unwrap();
    assert_that!(r.dir.join(DECK_DIR).join("themes").join(format!("{}.json", v.hex())).exists()).is_false();
    std::fs::remove_dir_all(&r.dir).ok();
}

/// Les valeurs d'exemple sont dans le pack : leur écriture écrit les documents de reprise.
#[test]
fn set_example_value_writes_the_resume_documents() {
    let data = crate::test_support::fresh_dir("oku-slides-example-");
    let dir = temp_dir();
    let mut opener = crate::test_support::opened_on(data.path());
    let mut s = crate::test_support_packs::pack_tab_from(&mut opener, data.path(), crate::BASE_PACK);
    assert_that!(s.resume(dir.clone())).is_true();
    let source = "#import \"/oku-slides/lib.typ\": widget, params as p\n\
                  #let widget = widget(\"essai\", params: (title: p.plain()), (args, ctx) => args.title)\n";
    s.handle(crate::Request::SetWidget { pack: None, name: "essai".into(), source: source.into() }).unwrap();
    s.flush_resume();
    let docs = [dir.join(DECK_DIR).join("document.json"), dir.join(PACK_DIR).join("document.json")];
    for d in &docs {
        std::fs::remove_file(d).unwrap();
    }
    let req = crate::Request::SetExampleValue { name: "essai".into(), param: "title".into(), value: "Météo".into() };
    s.handle(req).unwrap();
    s.flush_resume();
    assert_that!(docs.iter().filter(|d| d.exists()).count()).is_equal_to(2);
    std::fs::remove_dir_all(&dir).ok();
}

/// La reprise compacte un nœud marqué avant le délai (t-770).
#[test]
fn read_doc_compacts_a_node_marked_before_the_delay() {
    let r = resume();
    let mut with_slides = document();
    let mut roadmap = Deck::from_json(include_str!("../../../fixtures/roadmap.json")).unwrap();
    roadmap.theme = with_slides.sources.deck().theme.clone();
    with_slides.sources.apply(roadmap, "Slides", None).unwrap();
    r.write_snapshot(DECK_DIR, &DocSnapshot::of(&with_slides, &mut Vec::new()).unwrap()).unwrap();
    let path = r.dir.join(DECK_DIR).join("deck.loro");
    let doc = loro::LoroDoc::new();
    doc.import(&std::fs::read(&path).unwrap()).unwrap();
    let Some(loro::ValueOrContainer::Container(loro::Container::Tree(tree))) = doc.get_map("deck").get("slides") else {
        panic!("arbre du deck attendu")
    };
    let slide = tree.roots()[0];
    tree.get_meta(slide).unwrap().insert("@deleted/7", 1_i64).unwrap();
    doc.commit();
    std::fs::write(&path, doc.export(loro::ExportMode::Snapshot).unwrap()).unwrap();
    let limits = SourceLimits { replica_bytes: 1 << 24, total_bytes: 1 << 24, compact_after_secs: 5 * 86_400 };
    let back = r.read_doc(DECK_DIR, &defaults(), &mut ReadBudget::new(limits), &registry(), &store()).unwrap();
    let raw = loro::LoroDoc::new();
    raw.import(&back.sources.replica().snapshot().unwrap()).unwrap();
    let Some(loro::ValueOrContainer::Container(loro::Container::Tree(tree))) = raw.get_map("deck").get("slides") else {
        panic!("arbre du deck attendu")
    };
    assert_that!(tree.is_node_deleted(&slide).unwrap()).is_true();
    std::fs::remove_dir_all(&r.dir).ok();
}

/// Un onglet repris dont le deck est encore en version 8 (thème par id) : mis de côté, signalé comme ancien.
#[test]
fn resume_of_a_version_8_tab_with_unsaved_work_is_set_aside_as_outdated() {
    let data = crate::test_support::fresh_dir("oku-slides-resume-v8-");
    let dir = data.path().join("tab");
    let mut s = crate::test_support::session_on(data.path());
    assert_that!(s.resume(dir.clone())).is_true();
    s.apply("Thème", vec![crate::test_support::set_theme_op("pro")], None).unwrap();
    s.flush_resume();
    drop(s);
    let path = dir.join(DECK_DIR).join("deck.loro");
    let doc = loro::LoroDoc::new();
    doc.import(&std::fs::read(&path).unwrap()).unwrap();
    doc.get_map("deck").insert("version", 8_i64).unwrap();
    doc.commit();
    std::fs::write(&path, doc.export(loro::ExportMode::Snapshot).unwrap()).unwrap();
    let mut back = crate::test_support::session_on(data.path());
    assert_that!(back.resume_checked(dir.clone(), None)).is_equal_to(Resumed::Outdated);
    assert_that!(back.deck().theme.as_ref().map(oku_slides_core::Namespace::as_str))
        .is_equal_to(Some(crate::PAPIER_NAMESPACE));
    assert_that!(dir.exists()).is_false();
}

/// t-1879: a tab whose unsaved deck is still an app v12 replica (format 8, inline data) is
/// restored upgraded, never set aside as outdated: dirty, its data lifted, with the notice.
#[test]
fn resume_v12_state_upgrades_instead_of_outdated() {
    let data = crate::test_support::fresh_dir("oku-slides-resume-v12-");
    let dir = data.path().join("tab");
    let mut s = crate::test_support::session_on(data.path());
    assert_that!(s.resume(dir.clone())).is_true();
    s.apply("Thème", vec![crate::test_support::set_theme_op("pro")], None).unwrap();
    s.flush_resume();
    drop(s);
    let zip = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../fixtures/compat/v12.3.0.zip")).unwrap();
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(zip)).unwrap();
    let mut replica = Vec::new();
    std::io::Read::read_to_end(&mut archive.by_name("deck.loro").unwrap(), &mut replica).unwrap();
    std::fs::write(dir.join(DECK_DIR).join("deck.loro"), replica).unwrap();

    let mut back = crate::test_support::session_on(data.path());
    assert_that!(back.resume_checked(dir.clone(), None)).is_equal_to(Resumed::Restored);
    assert_that!(back.doc.sources.needs_upgrade()).is_false();
    assert_that!(back.doc.dirty).is_true();
    let upgraded = oku_slides_i18n::Localizer::new(Some("fr")).tr("notice-deck-upgraded");
    assert_that!(back.doc.notice.as_deref().unwrap_or_default()).contains(upgraded.as_str());
    let chart = back.deck().slides.iter().flat_map(|s| s.walk()).find(|l| l.element.id == "g1").unwrap();
    let option = chart.element.params.value("option").unwrap();
    assert_that!((option.get("dataset").is_none(), option["data"].is_string())).is_equal_to((true, true));
    assert_that!(dir.exists()).is_true();
}

/// Un état de la version 2 avec du travail non enregistré : mis de côté, signalé (`notice-tab-set-aside`).
#[test]
fn resume_version_2_state_is_set_aside() {
    let data = crate::test_support::fresh_dir("oku-slides-resume-v2-");
    let dir = data.path().join("tab");
    let mut s = crate::test_support::session_on(data.path());
    assert_that!(s.resume(dir.clone())).is_true();
    s.apply("Thème", vec![crate::test_support::set_theme_op("pro")], None).unwrap();
    s.flush_resume();
    drop(s);
    crate::test_support::edit_state(&dir, |state| state["version"] = serde_json::json!(2));
    let mut back = crate::test_support::session_on(data.path());
    assert_that!(back.resume_checked(dir.clone(), None)).is_equal_to(Resumed::Outdated);
    assert_that!(dir.exists()).is_false();
}

/// Whether `e` is a read refused for its size.
fn is_too_large(e: &ResumeError) -> bool {
    matches!(e, ResumeError::Access { source, .. } if source.kind() == StorageErrorKind::TooLarge)
}

/// `document.json` padded past `MAX_JSON_BYTES`, still valid JSON.
fn pad_document_json(r: &Resume, dirty: bool) {
    let pad = " ".repeat(usize::try_from(MAX_JSON_BYTES).unwrap() + 1);
    let json = format!("{{\"dirty\": {dirty}{pad}}}");
    std::fs::write(r.dir.join(DECK_DIR).join("document.json"), json).unwrap();
}

/// t-1206: `document.json` was read whole, whatever its size.
#[test]
fn issue_1206_read_doc_with_document_json_over_the_maximum_returns_error() {
    let r = resume();
    r.write_snapshot(DECK_DIR, &DocSnapshot::of(&document(), &mut Vec::new()).unwrap()).unwrap();
    pad_document_json(&r, false);
    let err = r.read_doc(DECK_DIR, &defaults(), &mut ReadBudget::new(limits(1 << 24)), &registry(), &store()).err();
    assert_that!(err.as_ref().is_some_and(is_too_large)).is_true();
    std::fs::remove_dir_all(&r.dir).ok();
}

#[test]
fn issue_1206_deck_unsaved_with_document_json_over_the_maximum_returns_false() {
    let r = resume();
    r.write_snapshot(DECK_DIR, &DocSnapshot::of(&document(), &mut Vec::new()).unwrap()).unwrap();
    pad_document_json(&r, true);
    assert_that!(r.deck_unsaved()).is_false();
    std::fs::remove_dir_all(&r.dir).ok();
}

/// t-1206: assets, fonts, packs and themes were read without a bound; they share `total_bytes`.
#[test]
fn issue_1206_read_doc_with_files_over_the_total_budget_returns_error() {
    let r = resume();
    r.write_snapshot(DECK_DIR, &DocSnapshot::of(&document(), &mut Vec::new()).unwrap()).unwrap();
    std::fs::write(r.dir.join(DECK_DIR).join("assets").join("ab"), vec![0u8; 65_536]).unwrap();
    // Room for a few entries (t-1382), not for the 64 KiB file.
    let limits = SourceLimits { replica_bytes: 1 << 24, total_bytes: 16_384, compact_after_secs: 0 };
    let err = r.read_doc(DECK_DIR, &defaults(), &mut ReadBudget::new(limits), &registry(), &store()).err();
    assert_that!(err.as_ref().is_some_and(is_too_large)).is_true();
    std::fs::remove_dir_all(&r.dir).ok();
}

/// t-1382: the documents of one tab (a pack tab reads `pack/` then `deck/`) share one budget.
#[test]
fn issue_1382_read_doc_of_two_documents_shares_one_budget() {
    let r = resume();
    for sub in [DECK_DIR, PACK_DIR] {
        r.write_snapshot(sub, &DocSnapshot::of(&document(), &mut Vec::new()).unwrap()).unwrap();
        std::fs::write(r.dir.join(sub).join("assets").join("ab"), vec![0u8; 100_000]).unwrap();
    }
    // Room for one document (100 kB and a few entries), not for both.
    let limits = SourceLimits { replica_bytes: 1 << 24, total_bytes: 150_000, compact_after_secs: 0 };
    assert_that!(r.read_doc(PACK_DIR, &defaults(), &mut ReadBudget::new(limits), &registry(), &store()).is_ok())
        .is_true();
    let mut shared = ReadBudget::new(limits);
    r.read_doc(PACK_DIR, &defaults(), &mut shared, &registry(), &store()).unwrap();
    let err = r.read_doc(DECK_DIR, &defaults(), &mut shared, &registry(), &store()).err();
    let exhausted = |e: &ResumeError| is_too_large(e) || matches!(e, ResumeError::BudgetExhausted { .. });
    assert_that!(err.as_ref().is_some_and(exhausted)).is_true();
    std::fs::remove_dir_all(&r.dir).ok();
}

#[test]
fn issue_1206_read_doc_within_the_total_budget_reads_every_file() {
    let r = resume();
    r.write_snapshot(DECK_DIR, &DocSnapshot::of(&document(), &mut Vec::new()).unwrap()).unwrap();
    let limits = SourceLimits { replica_bytes: 1 << 24, total_bytes: 1 << 24, compact_after_secs: 0 };
    let back = r.read_doc(DECK_DIR, &defaults(), &mut ReadBudget::new(limits), &registry(), &store()).unwrap();
    assert_that!((back.sources.assets.len(), back.sources.fonts.len())).is_equal_to((1, 1));
    std::fs::remove_dir_all(&r.dir).ok();
}

#[test]
fn resumed_document_keeps_only_the_bases_its_tags_pin_or_it_reads() {
    use oku_slides_data::{BaseRef, Data, DataId, Source, Table};
    let (r, store) = (resume(), store());
    let mut doc = document();
    let adopt = |name: &str| {
        let src = temp_dir().join(name);
        std::fs::write(&src, name.as_bytes()).unwrap();
        store.adopt(&src, 1 << 10).unwrap()
    };
    let (pinned, loose, current) = (adopt("pinned.parquet"), adopt("loose.parquet"), adopt("current.parquet"));
    doc.sources.bases.extend([pinned.clone(), loose.clone()]);
    let mut deck = doc.sources.deck().clone();
    let tag = serde_json::json!({ "name": "T1", "date": "2026-11-28T10:00:00Z", "frontier": "0a0b",
        "bases": [pinned.as_str()] });
    deck.tags.insert(oku_slides_core::TagId::try_from("t1".to_owned()).unwrap(), serde_json::from_value(tag).unwrap());
    // A manual data, then compacted over `current`: the base it reads now.
    let d1 = DataId::try_from("d1".to_owned()).unwrap();
    let table: Table = serde_json::from_value(serde_json::json!({ "generation": "g", "columns": [], "rows": [] }))
        .unwrap_or_else(|e| panic!("{e}"));
    let data = Data { name: "d".to_owned(), label: None, inline: false, source: Source::Manual(table) };
    deck.data.insert(d1.clone(), std::sync::Arc::new(data));
    doc.sources.apply(deck, "tag", None).unwrap();
    let base = BaseRef { id: current.clone(), bytes: 15, rows: 0, columns: Vec::new() };
    let from = doc.sources.deck().data[&d1].table().unwrap().clone();
    assert_that!(doc.sources.compact_data(&d1, &from, "e1".to_owned(), base).unwrap()).is_true();
    r.write_snapshot(DECK_DIR, &DocSnapshot::of(&doc, &mut Vec::new()).unwrap()).unwrap();
    let back = r.read_doc(DECK_DIR, &defaults(), &mut ReadBudget::new(limits(1 << 24)), &registry(), &store).unwrap();
    assert_that!(back.sources.bases).is_equal_to(std::collections::BTreeSet::from([pinned, current]));
    std::fs::remove_dir_all(&r.dir).ok();
}
