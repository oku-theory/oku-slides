//! A deck written by app v12 (`fixtures/compat/v12.3.0.zip`, never regenerated) opens upgraded:
//! its inline data lifted into deck data, the replica brought to the current format by the silent
//! `oku-lift` commit, the tab dirty with a notice and nothing to undo (t-1879).
#![expect(clippy::panic, reason = "test helpers fail through panic!, out of reach of allow-panic-in-tests")]

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use oku_slides_core::{Deck, ListBinding, ParamValue, SourceBundle, SourceLimits, WidgetRegistry};
use oku_slides_data::{CellRead, DataCell, DataId, Table};
use oku_slides_session::{
    Fonts, Localizer, Platform, Session, SessionErrorKind, Settings, Workspace, WorkspaceRequest, lift_stored,
};
use serde_json::{Value, json};
use speculoos::prelude::*;

const MIB: usize = 1024 * 1024;
const LIMITS: SourceLimits = SourceLimits { replica_bytes: 64 * MIB, total_bytes: 256 * MIB, compact_after_secs: 0 };

/// A fresh data folder, removed at the end of the test.
fn data_dir() -> tempfile::TempDir {
    tempfile::Builder::new().prefix("oku-slides-compat-").tempdir().unwrap_or_else(|e| panic!("data dir: {e}"))
}

/// Settings isolated in `data`, messages in `locale`.
fn settings(data: &Path, locale: &str) -> Settings {
    let mut settings = Settings::defaults().unwrap_or_else(|e| panic!("default settings: {e}"));
    settings.paths.data = Some(data.to_owned());
    settings.paths.decks = Some(data.join("decks"));
    settings.i18n.locale = Some(locale.into());
    settings
}

fn platform(data: &Path, locale: &str) -> Platform {
    Platform::with_settings(settings(data, locale)).unwrap_or_else(|e| panic!("platform: {e}"))
}

fn session(data: &Path, locale: &str) -> Session {
    Session::new(Fonts::default(), &platform(data, locale)).unwrap_or_else(|e| panic!("session: {}", e.one_line()))
}

/// The probe of the built-in packs `base` and `essentiel`, the live registry's widgets.
fn builtin_probe() -> Value {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../fixtures/widgets/builtin-registry.json");
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn registry_of(probe: Value) -> Arc<WidgetRegistry> {
    let probe = serde_json::from_value(probe).unwrap_or_else(|e| panic!("probe: {e}"));
    Arc::new(WidgetRegistry::from_probe(probe).unwrap_or_else(|e| panic!("probe: {e}")))
}

/// The built-in registry plus the test pack `test-el` the fixtures were written with: its widget
/// `liste` has the flat list `etapes` (`date`, `texte` plain, `note` rich).
fn list_registry() -> Arc<WidgetRegistry> {
    list_registry_in("test-el")
}

/// The built-in registry plus that widget `liste` in a pack of namespace `namespace`.
fn list_registry_in(namespace: &str) -> Arc<WidgetRegistry> {
    let mut probe = builtin_probe();
    let liste = json!({
        "name": "liste",
        "category": "element",
        "params": [{
            "name": "etapes",
            "type": "list",
            "item": [
                { "name": "date", "type": "plain" },
                { "name": "texte", "type": "plain", "default": "Nouvelle étape" },
                { "name": "note", "type": "rich" }
            ],
            "default": [{ "date": "2019" }]
        }]
    });
    let Some(packs) = probe["packs"].as_array_mut() else { panic!("probe: no packs") };
    packs.push(json!({ "namespace": namespace, "kind": "widgets", "widgets": [liste] }));
    registry_of(probe)
}

/// The sources of fixture `name`, read with `registry`.
fn fixture_with(name: &str, registry: Arc<WidgetRegistry>) -> SourceBundle {
    let path = format!("{}/../../fixtures/compat/{name}.zip", env!("CARGO_MANIFEST_DIR"));
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    SourceBundle::from_zip(&bytes, LIMITS, registry).unwrap_or_else(|e| panic!("{name} refused: {e}")).0
}

/// The sources of fixture `name`, read with the widgets it was written with.
fn fixture(name: &str) -> SourceBundle {
    fixture_with(name, list_registry())
}

/// The file path an opened fixture carries, as `Session::open` gives it.
fn file_of(data: &Path, name: &str) -> PathBuf {
    data.join(format!("{name}.oku-slides.pdf"))
}

/// A session in `locale` holding fixture `name`, loaded as `Session::open` loads a read file.
fn opened(data: &Path, locale: &str, name: &str) -> Session {
    let mut s = session(data, locale);
    s.load(fixture(name), Some(file_of(data, name))).unwrap_or_else(|e| panic!("load {name}: {}", e.one_line()));
    s
}

/// The value param `param` of element `id`, wherever it sits in `deck`.
fn param<'d>(deck: &'d Deck, id: &str, param: &str) -> &'d Value {
    let located = deck.slides.iter().flat_map(|s| s.walk()).find(|l| l.element.id == id);
    let element = located.unwrap_or_else(|| panic!("no element {id}")).element;
    element.params.value(param).unwrap_or_else(|| panic!("element {id} has no value param {param}"))
}

fn table<'d>(deck: &'d Deck, id: &DataId) -> &'d Table {
    deck.data.get(id).and_then(|d| d.table()).unwrap_or_else(|| panic!("no table for data {id:?}"))
}

/// The data id the view option `option` is bound to.
fn bound(option: &Value) -> DataId {
    let id = option["data"].as_str().unwrap_or_else(|| panic!("not bound to data: {option}"));
    DataId::try_from(id.to_owned()).unwrap_or_else(|e| panic!("data id {id}: {e}"))
}

/// The header and cells of data `id`, row by row in its column order.
fn cells(deck: &Deck, id: &DataId) -> Vec<Vec<DataCell>> {
    let table = table(deck, id);
    let header = table.columns.iter().map(|c| DataCell::Text(c.name.clone())).collect();
    let read = |row: &str, column: &str| match table.cell(row, column) {
        CellRead::Overlay(c) => c.clone(),
        CellRead::Null | CellRead::Cleared => DataCell::Null,
        CellRead::Base => panic!("base cell in a lifted data"),
    };
    let rows = table.rows.iter().map(|row| table.columns.iter().map(|c| read(row, &c.id)).collect());
    std::iter::once(header).chain(rows).collect()
}

fn text(s: &str) -> DataCell {
    DataCell::Text(s.to_owned())
}

fn num(n: f64) -> DataCell {
    DataCell::Number(n)
}

/// Whether some value param of `deck`, at any depth, still holds an inline `dataset`.
fn holds_dataset(deck: &Deck) -> bool {
    fn within(v: &Value) -> bool {
        match v {
            Value::Object(map) => map.contains_key("dataset") || map.values().any(within),
            Value::Array(items) => items.iter().any(within),
            _ => false,
        }
    }
    let params = deck.slides.iter().flat_map(|s| s.walk()).flat_map(|l| l.element.params.iter());
    params.filter_map(|(_, p)| if let ParamValue::Value(v) = p { Some(v) } else { None }).any(within)
}

#[test]
fn open_v12_deck_lifts_inline_data_into_deck_data() {
    let data = data_dir();
    let s = opened(data.path(), "en", "v12.3.0");
    let deck = s.deck();
    assert_that!(s.sources_for_tests().needs_upgrade()).is_false();

    let chart = bound(param(deck, "g1", "option"));
    // The generator's cells: 15 significant digits on Jan, Feb's cost empty.
    assert_that!(cells(deck, &chart)).is_equal_to(vec![
        vec![text("Month"), text("Sales"), text("Cost")],
        vec![text("Jan"), num(1_234.567_890_123_45), num(800.0)],
        vec![text("Feb"), num(1_500.0), DataCell::Null],
        vec![text("Mar"), num(1_720.5), num(950.0)],
        vec![text("Apr"), num(1_810.0), num(1_020.0)],
    ]);
    let table = bound(param(deck, "tb1", "data"));
    assert_that!(cells(deck, &table)).is_equal_to(vec![
        vec![text("City"), text("Country"), text("Note")],
        vec![text("Paris"), text("France"), text("**Capital** city")],
        vec![text("Lyon"), text("France"), text("Second city")],
        vec![text("Nantes"), text("France"), text("West")],
    ]);

    // The flat list is a view on a deck data holding its three items.
    let list = param(deck, "l1", "etapes");
    let binding = ListBinding::from_value(list).unwrap_or_else(|| panic!("etapes is not a binding: {list}"));
    let rows: Vec<&str> = table_rows(deck, &binding.data);
    assert_that!(rows).is_equal_to(vec!["a", "b", "c"]);

    assert_that!(holds_dataset(deck)).is_false();
}

fn table_rows<'d>(deck: &'d Deck, id: &DataId) -> Vec<&'d str> {
    table(deck, id).rows.iter().collect()
}

#[test]
fn open_v12_deck_is_dirty_with_upgraded_notice() {
    for locale in ["en", "de"] {
        let data = data_dir();
        let s = opened(data.path(), locale, "v12.3.0");
        let snapshot = s.snapshot();
        let expected = Localizer::new(Some(locale)).tr("notice-deck-upgraded");
        assert_that!(snapshot.dirty).is_true();
        assert_that!(snapshot.notice).is_equal_to(Some(expected.as_str()));
        assert_that!(expected.as_str()).is_not_equal_to("notice-deck-upgraded");
    }
    let (en, de) = (Localizer::new(Some("en")), Localizer::new(Some("de")));
    assert_that!(de.tr("notice-deck-upgraded")).is_not_equal_to(en.tr("notice-deck-upgraded"));
}

#[test]
fn open_v12_deck_has_nothing_to_undo() {
    let data = data_dir();
    let s = opened(data.path(), "en", "v12.3.0");
    assert_that!(s.snapshot().can_undo).is_false();
}

#[test]
fn close_upgraded_deck_asks_to_save() {
    let data = data_dir();
    let ws = Workspace::resume(Fonts::default(), &platform(data.path(), "en"), &data.path().join("resume"))
        .unwrap_or_else(|e| panic!("workspace: {}", e.one_line()));
    let ws = Mutex::new(ws);
    let path = file_of(data.path(), "v12.3.0");
    Workspace::with_session(&ws, "t-1", |s| s.load(fixture("v12.3.0"), Some(path)))
        .0
        .unwrap_or_else(|e| panic!("tab t-1: {}", e.one_line()))
        .unwrap_or_else(|e| panic!("load: {}", e.one_line()));
    let close: WorkspaceRequest =
        serde_json::from_value(json!({ "cmd": "close", "tab": "t-1" })).unwrap_or_else(|e| panic!("request: {e}"));
    let refused = Workspace::apply(&ws, close).err().map(|e| e.kind());
    assert_that!(refused).is_equal_to(Some(SessionErrorKind::Unsaved));
}

#[test]
fn open_v13_deck_is_not_dirty() {
    let data = data_dir();
    let s = opened(data.path(), "en", "v13.0.1");
    let snapshot = s.snapshot();
    assert_that!(snapshot.dirty).is_false();
    assert_that!(snapshot.notice).is_none();
    assert_that!(snapshot.can_undo).is_false();
}

/// The deck as the v12 app saved it (default packs pinned) opens on the built-in widgets alone.
#[test]
fn open_v12_app_deck_lifts_inline_data_into_deck_data() {
    let data = data_dir();
    let mut s = session(data.path(), "en");
    let sources = fixture_with("v12.3.0-app", registry_of(builtin_probe()));
    s.load(sources, Some(file_of(data.path(), "v12.3.0-app"))).unwrap_or_else(|e| panic!("load: {}", e.one_line()));
    let deck = s.deck();
    assert_that!(s.sources_for_tests().needs_upgrade()).is_false();
    assert_that!(s.snapshot().dirty).is_true();
    let chart = bound(param(deck, "g1", "option"));
    assert_that!(cells(deck, &chart)).is_equal_to(vec![
        vec![text("Month"), text("Sales"), text("Cost")],
        vec![text("Jan"), num(1_234.567_890_123_45), num(800.0)],
        vec![text("Feb"), num(1_500.0), DataCell::Null],
        vec![text("Mar"), num(1_720.5), num(950.0)],
        vec![text("Apr"), num(1_810.0), num(1_020.0)],
    ]);
    let table = bound(param(deck, "tb1", "data"));
    assert_that!(cells(deck, &table).len()).is_equal_to(4);
    assert_that!(holds_dataset(deck)).is_false();
}

// ---- History and merge of pre-upgrade versions (t-1880) ----------------------------------

/// The cells the generators wrote in chart `g1`.
fn chart_cells() -> Vec<Vec<DataCell>> {
    vec![
        vec![text("Month"), text("Sales"), text("Cost")],
        vec![text("Jan"), num(1_234.567_890_123_45), num(800.0)],
        vec![text("Feb"), num(1_500.0), DataCell::Null],
        vec![text("Mar"), num(1_720.5), num(950.0)],
        vec![text("Apr"), num(1_810.0), num(1_020.0)],
    ]
}

/// A session in `locale` holding the app-saved v12 fixture, opened on the built-in widgets, its
/// open notice already shown.
fn opened_app(data: &Path, locale: &str) -> Session {
    let mut s = session(data, locale);
    let sources = fixture_with("v12.3.0-app", registry_of(builtin_probe()));
    s.load(sources, Some(file_of(data, "v12.3.0-app"))).unwrap_or_else(|e| panic!("load: {}", e.one_line()));
    shown(&mut s);
    s
}

/// Sends the shown document's snapshot, as the UI asks for it: its notice shows once.
fn shown(s: &mut Session) {
    let req: oku_slides_session::Request =
        serde_json::from_value(json!({ "cmd": "snapshot" })).unwrap_or_else(|e| panic!("request: {e}"));
    ok(s.handle(req), "snapshot");
}

fn ok<T>(r: oku_slides_session::Result<T>, what: &str) -> T {
    r.unwrap_or_else(|e| panic!("{what}: {}", e.one_line()))
}

/// One undoable edit applying `op`.
fn edit(s: &mut Session, op: &Value) {
    let req: oku_slides_session::Request =
        serde_json::from_value(json!({ "cmd": "apply", "label": "Edit", "ops": [op] }))
            .unwrap_or_else(|e| panic!("request: {e}"));
    ok(s.handle(req), "edit");
}

/// The PDF `s` saves at `path`, its sources replaced by `zip`.
fn pdf_with_sources(s: &mut Session, path: &Path, zip: &[u8]) {
    ok(s.save(Some(path)), "save");
    let pdf = std::fs::read(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let bare = oku_slides_pdf::strip_sources(&pdf).unwrap_or_else(|e| panic!("strip: {e}"));
    let with = oku_slides_pdf::embed_sources(&bare, zip).unwrap_or_else(|e| panic!("embed: {e}"));
    std::fs::write(path, with).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
}

fn fixture_bytes(name: &str) -> Vec<u8> {
    let path = format!("{}/../../fixtures/compat/{name}.zip", env!("CARGO_MANIFEST_DIR"));
    std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

#[test]
fn history_lists_pre_upgrade_versions() {
    let data = data_dir();
    // The app-saved deck pins its packs and theme: opening it adopts nothing, only upgrades.
    let mut s = opened_app(data.path(), "en");
    ok(s.history_open(), "history");
    let versions = ok(s.history_versions(), "versions");
    let labels: Vec<Option<&str>> = versions.iter().map(|v| v.label.as_deref()).collect();
    let authors: Vec<Option<&str>> = versions.iter().map(|v| v.author.as_deref()).collect();
    assert_that!(labels).is_equal_to(vec![None, Some("Figures")]);
    assert_that!(authors).is_equal_to(vec![Some("Alice"), Some("Alice")]);
}

#[test]
fn history_preview_of_pre_upgrade_version_renders_chart_data() {
    let data = data_dir();
    let mut s = opened_app(data.path(), "en");
    let live = s.deck().clone();
    ok(s.history_open(), "history");
    // The oldest version holding the chart: `Figures`, before the upgrade.
    ok(s.history_seek(1), "seek");
    let shown = s.deck();
    assert_that!(holds_dataset(shown)).is_false();
    assert_that!(cells(shown, &bound(param(shown, "g1", "option")))).is_equal_to(chart_cells());
    let snapshot = s.snapshot();
    let no_dataset = Localizer::new(Some("en")).tr("chart-no-dataset");
    assert_that!(snapshot.warnings.iter().any(|w| w.text.contains(&no_dataset))).is_false();
    // Preview data are thrown away: the live deck, its dirty flag and notices are untouched.
    assert_that!(snapshot.notice).is_none();
    ok(s.history_close(), "close");
    assert_that!(s.deck()).is_equal_to(&live);
    assert_that!(s.snapshot().notice).is_none();
}

#[test]
fn history_restore_of_pre_upgrade_version_writes_current_format() {
    let data = data_dir();
    let mut s = opened_app(data.path(), "en");
    ok(s.history_open(), "history");
    ok(s.history_seek(1), "seek");
    ok(s.history_restore(), "restore");
    assert_that!(cells(s.deck(), &bound(param(s.deck(), "g1", "option")))).is_equal_to(chart_cells());
    let path = data.path().join("restored.oku-slides.pdf");
    ok(s.save(Some(&path)), "save");

    let mut reopened = session(data.path(), "en");
    ok(reopened.open(&path), "reopen");
    assert_that!(reopened.sources_for_tests().needs_upgrade()).is_false();
    let deck = reopened.deck();
    assert_that!(cells(deck, &bound(param(deck, "g1", "option")))).is_equal_to(chart_cells());

    // The restore is one undo step.
    assert_that!(s.snapshot().can_undo).is_true();
    ok(s.undo(), "undo");
    assert_that!(s.snapshot().can_undo).is_false();
}

#[test]
fn merge_v12_copy_into_its_upgraded_copy_changes_nothing() {
    let data = data_dir();
    let mut s = opened_app(data.path(), "en");
    let old = data.path().join("old.oku-slides.pdf");
    pdf_with_sources(&mut s, &old, &fixture_bytes("v12.3.0-app"));
    let before = s.deck().clone();
    let report = ok(s.merge_file(&old), "merge");
    assert_that!(report.changes).is_equal_to(0);
    assert_that!(report.lost).is_empty();
    assert_that!(s.deck().data.len()).is_equal_to(before.data.len());
    assert_that!(s.deck()).is_equal_to(&before);
}

#[test]
fn merge_two_independent_upgrades_salvages_the_losing_edit() {
    for b_into_a in [true, false] {
        let data = data_dir();
        let mut a = opened_app(data.path(), "en");
        let mut b = opened_app(data.path(), "en");
        edit(
            &mut a,
            &json!({ "op": "set_param", "target": { "slide": "s1" }, "param": "title", "value": "Figures of A" }),
        );
        edit(&mut b, &json!({ "op": "set_notes", "slide": "s1", "notes": "Notes of B" }));
        // B edits a lifted cell: Mar's Cost, 950 → 77.
        let b_chart = bound(param(b.deck(), "g1", "option"));
        let t = b.deck().data[&b_chart].table().unwrap_or_else(|| panic!("no table")).clone();
        let row = t.rows.iter().nth(2).unwrap_or_else(|| panic!("no Mar row")).to_owned();
        let set = json!({ "op": "set_cell", "row": row, "column": t.columns[2].id.clone(), "value": 77 });
        edit(&mut b, &json!({ "op": "edit_data", "data": b_chart.as_str(), "change": set }));
        let mut b_cells = chart_cells();
        b_cells[3][2] = num(77.0);
        // Both copies lifted the same stored deck: their data drew the same ids (t-1852).
        let copies: BTreeSet<DataId> = a.deck().data.keys().cloned().collect();
        assert_that!(b.deck().data.keys().cloned().collect::<BTreeSet<_>>()).is_equal_to(&copies);
        let (mut into, mut from) = if b_into_a { (a, b) } else { (b, a) };
        let theirs = data.path().join("theirs.oku-slides.pdf");
        ok(from.save(Some(&theirs)), "save");
        ok(into.merge_file(&theirs), "merge");

        let deck = into.deck();
        let slide = deck.slides.iter().find(|s| s.id == "s1").unwrap_or_else(|| panic!("no s1"));
        assert_that!(slide.params.text("title")).is_equal_to(Some("Figures of A"));
        assert_that!(slide.notes.as_str()).is_equal_to("Notes of B");
        // Both copies' data are there under their shared ids; B's edited chart data, when it
        // loses its key, is salvaged as a duplicate holding B's edit (t-1880).
        let keys: BTreeSet<DataId> = deck.data.keys().cloned().collect();
        assert_that!(keys.is_superset(&copies)).is_true();
        // Which side wins the chart data's key follows Loro's conflict order, not the direction:
        // when B's edit wins, nothing is lost and no duplicate is made (no extra); when it
        // loses, its salvage adds exactly one duplicate. Either way B's cells exist once.
        let extra: Vec<&DataId> = keys.difference(&copies).collect();
        assert_that!(extra.len()).is_less_than_or_equal_to(1);
        assert_that!(keys.iter().filter(|id| cells(deck, id) == b_cells).count()).is_equal_to(1);
        // The chart shows the winning side: B's edited cells, or A's lifted ones.
        let chart = cells(deck, &bound(param(deck, "g1", "option")));
        assert_that!(chart == b_cells || chart == chart_cells()).is_true();
        assert_that!(cells(deck, &bound(param(deck, "tb1", "data"))).len()).is_equal_to(4);
        // The duplicate no view names is unused (the data list shows `ui-data-unused` for it);
        // no element's ref was rewritten.
        let unused: Vec<&DataId> = keys.iter().filter(|id| deck.data_users(id).is_empty()).collect();
        assert_that!(unused).is_equal_to(extra);
    }
}

/// `bundle` with its replica changed by `forge` in raw Loro, as an older app or peer wrote it,
/// read back with the built-in widgets; and what `forge` returned.
fn forged<T>(bundle: &SourceBundle, forge: impl FnOnce(&loro::LoroDoc) -> T) -> (SourceBundle, T) {
    let snapshot = bundle.replica().snapshot().unwrap_or_else(|e| panic!("snapshot: {e}"));
    let doc = loro::LoroDoc::new();
    doc.import(&snapshot).unwrap_or_else(|e| panic!("import: {e}"));
    let out = forge(&doc);
    let bytes = doc.export(loro::ExportMode::Snapshot).unwrap_or_else(|e| panic!("export: {e}"));
    let registry = registry_of(builtin_probe());
    let (replica, read) = oku_slides_core::DeckReplica::from_snapshot(&bytes, LIMITS.replica(), registry)
        .unwrap_or_else(|e| panic!("forged replica: {e}"));
    let (forged, _) = SourceBundle::from_replica(
        replica,
        read,
        (*bundle.assets).clone(),
        bundle.fonts.clone(),
        bundle.packs.clone(),
        bundle.themes.clone(),
        bundle.kept_bases(),
    );
    (forged, out)
}

/// `bundle`'s replica with a format-8 write by another peer: chart `g1`'s option gets a
/// `dataset` of `{columns, rows}` containers, as app v12 stored inline data.
fn with_old_peer_dataset(bundle: &SourceBundle) -> SourceBundle {
    use loro::{LoroMap, LoroMovableList, ValueOrContainer};
    forged(bundle, |doc| {
        let Some(ValueOrContainer::Container(loro::Container::Tree(tree))) = doc.get_map("deck").get("slides") else {
            panic!("no deck tree")
        };
        let node =
            tree.get_nodes(false)
                .into_iter()
                .map(|n| n.id)
                .find(|id| {
                    tree.get_meta(*id).ok().and_then(|m| m.get("id")).is_some_and(
                        |v| matches!(v, ValueOrContainer::Value(loro::LoroValue::String(s)) if &*s == "g1"),
                    )
                })
                .unwrap_or_else(|| panic!("no node g1"));
        let meta = tree.get_meta(node).unwrap_or_else(|e| panic!("meta: {e}"));
        let map_of = |m: &LoroMap, key: &str| match m.get(key) {
            Some(ValueOrContainer::Container(loro::Container::Map(m))) => m,
            _ => panic!("no map {key}"),
        };
        let option = map_of(&map_of(&meta, "params"), "option");
        let fail = |e: loro::LoroError| -> ! { panic!("forge: {e}") };
        let dataset = option.insert_container("dataset", LoroMap::new()).unwrap_or_else(|e| fail(e));
        let columns = dataset.insert_container("columns", LoroMovableList::new()).unwrap_or_else(|e| fail(e));
        for c in ["Month", "Sales"] {
            columns.push(c).unwrap_or_else(|e| fail(e));
        }
        let rows = dataset.insert_container("rows", LoroMovableList::new()).unwrap_or_else(|e| fail(e));
        let row = rows.push_container(LoroMap::new()).unwrap_or_else(|e| fail(e));
        row.insert("id", "r1").unwrap_or_else(|e| fail(e));
        let row_cells = row.insert_container("cells", LoroMap::new()).unwrap_or_else(|e| fail(e));
        row_cells.insert("Month", "Jan").unwrap_or_else(|e| fail(e));
        row_cells.insert("Sales", 9_999_i64).unwrap_or_else(|e| fail(e));
        doc.commit();
    })
    .0
}

#[test]
fn merge_old_peer_dataset_keeps_existing_ref() {
    let data = data_dir();
    let mut s = opened_app(data.path(), "en");
    let chart = bound(param(s.deck(), "g1", "option"));
    let theirs = with_old_peer_dataset(s.sources_for_tests());
    assert_that!(param(theirs.deck(), "g1", "option").get("dataset")).is_some();
    let zip = theirs.to_zip().unwrap_or_else(|e| panic!("zip: {e}"));

    // The bundle-level lift names the element whose inline data it dropped.
    let labels = oku_slides_chart::ChartLabels::new(&Localizer::new(Some("en")));
    let ours = s.sources_for_tests().to_zip().unwrap_or_else(|e| panic!("zip: {e}"));
    let mut ours =
        SourceBundle::from_zip(&ours, LIMITS, registry_of(builtin_probe())).unwrap_or_else(|e| panic!("ours: {e}")).0;
    let again =
        SourceBundle::from_zip(&zip, LIMITS, registry_of(builtin_probe())).unwrap_or_else(|e| panic!("theirs: {e}")).0;
    ours.merge(again).unwrap_or_else(|e| panic!("merge: {e}"));
    let lifted = lift_stored(&mut ours, &labels).unwrap_or_else(|e| panic!("lift: {}", e.one_line()));
    let keys: Vec<(&str, Option<&str>)> =
        lifted.dropped.iter().map(|i| (i.message.id(), i.element.as_deref())).collect();
    assert_that!(keys).is_equal_to(vec![("issue-data-inline-dropped", Some("g1"))]);

    // The session merge keeps the ref and its data, and says what it dropped.
    let path = data.path().join("old-peer.oku-slides.pdf");
    pdf_with_sources(&mut s, &path, &zip);
    shown(&mut s);
    ok(s.merge_file(&path), "merge");
    let deck = s.deck();
    assert_that!(bound(param(deck, "g1", "option"))).is_equal_to(&chart);
    assert_that!(holds_dataset(deck)).is_false();
    assert_that!(cells(deck, &chart)).is_equal_to(chart_cells());
    let dropped = Localizer::new(Some("en")).tr_with("notice-unreadable-parts", &[("count", 1.into())]);
    assert_that!(s.snapshot().notice.unwrap_or_default()).contains(dropped.as_str());
}

#[test]
fn merge_old_peer_dataset_adds_no_history_version() {
    let data = data_dir();
    let mut s = opened_app(data.path(), "en");
    let theirs = with_old_peer_dataset(s.sources_for_tests());
    let zip = theirs.to_zip().unwrap_or_else(|e| panic!("zip: {e}"));
    let path = data.path().join("old-peer.oku-slides.pdf");
    pdf_with_sources(&mut s, &path, &zip);
    // The versions of the two copies merged, before any lift.
    let ours = s.sources_for_tests().to_zip().unwrap_or_else(|e| panic!("zip: {e}"));
    let mut expected =
        SourceBundle::from_zip(&ours, LIMITS, registry_of(builtin_probe())).unwrap_or_else(|e| panic!("ours: {e}")).0;
    let again =
        SourceBundle::from_zip(&zip, LIMITS, registry_of(builtin_probe())).unwrap_or_else(|e| panic!("theirs: {e}")).0;
    expected.merge(again).unwrap_or_else(|e| panic!("merge: {e}"));

    ok(s.merge_file(&path), "merge");
    // The lift stripped the dataset, in a commit that is no user edit.
    assert_that!(holds_dataset(s.deck())).is_false();
    assert_that!(labelled(s.sources_for_tests())).is_equal_to(labelled(&expected));
}

/// The label and author of each History version.
type Labelled = Vec<(Option<String>, Option<String>)>;

/// The label and author of each History version of `sources`.
fn labelled(sources: &SourceBundle) -> Labelled {
    sources.history().versions().iter().map(|v| (v.label.clone(), v.author.clone())).collect()
}

// ---- A list only the deck's own registry knows (t-1875) ----------------------------------

/// A widget of the deck's own pack with the flat list `etapes`: the built-in registry, which
/// reads the opened file, does not know it; the deck's registry, installed after, does.
const LIST_WIDGET: &str = r#"#import "/oku-slides/lib.typ": widget, params as p
#let widget = widget("liste", params: (etapes: p.list(item: (date: p.plain(), texte: p.plain(), note: p.rich()))),
  (args, ctx) => [#args.etapes.len()])
"#;

/// A v12 file whose element `l1` of the deck's own widget `deck/liste` holds inline items, made in
/// `data`; the label and author of each History version it holds, and its frontier.
fn v12_file_with_pack_list(data: &Path) -> (PathBuf, Labelled, oku_slides_core::TagFrontier) {
    let mut s = session(data, "en");
    ok(s.new_deck(), "new deck");
    let change = ok(s.set_widget(None, "liste", LIST_WIDGET.into()), "set_widget");
    assert_that!(change.saved).is_true();
    let slide = s.snapshot().slides[1].id.to_string();
    let add = json!({
        "op": "add_element",
        "slot": { "owner": { "slide": slide }, "param": "blocks" },
        "element": { "id": "l1", "kind": "deck/liste" }
    });
    edit(&mut s, &add);

    // The items written inline, as v12 stored a flat list (with the widget's own registry, as
    // v12 wrote them), then the replica set back to format 8.
    let zip = s.sources_for_tests().to_zip().unwrap_or_else(|e| panic!("zip: {e}"));
    let mut bundle =
        SourceBundle::from_zip(&zip, LIMITS, list_registry_in("deck")).unwrap_or_else(|e| panic!("sources: {e}")).0;
    let mut deck = bundle.deck().clone();
    let items: Vec<oku_slides_core::ListItem> = serde_json::from_value(json!([
        { "id": "a", "date": "2019", "texte": "A" },
        { "id": "b", "date": "2020", "texte": "B" }
    ]))
    .unwrap_or_else(|e| panic!("items: {e}"));
    let blocks =
        deck.slide_mut(&slide).and_then(|s| s.params.slot_mut("blocks")).unwrap_or_else(|| panic!("no blocks"));
    let l1 = blocks.iter_mut().find(|e| e.id == "l1").unwrap_or_else(|| panic!("no l1"));
    l1.params.set("etapes", ParamValue::List(items));
    oku_slides_core::canonicalize(&mut deck);
    bundle.apply(deck, "Inline list", None).unwrap_or_else(|e| panic!("apply: {e}"));
    let (old, ()) = forged(&bundle, |doc| {
        doc.get_map("meta").insert("format", 8_i64).unwrap_or_else(|e| panic!("format: {e}"));
        doc.commit();
    });
    assert_that!(old.needs_upgrade()).is_true();
    assert_that!(matches!(param_of(old.deck(), "l1", "etapes"), Some(ParamValue::List(_)))).is_true();

    let path = data.join("pack-list.oku-slides.pdf");
    pdf_with_sources(&mut s, &path, &old.to_zip().unwrap_or_else(|e| panic!("zip: {e}")));
    (path, labelled(&old), old.replica().tag_frontier())
}

/// The param `param` of element `id`, wherever it sits in `deck`.
fn param_of<'d>(deck: &'d Deck, id: &str, param: &str) -> Option<&'d ParamValue> {
    let located = deck.slides.iter().flat_map(|s| s.walk()).find(|l| l.element.id == id);
    located.unwrap_or_else(|| panic!("no element {id}")).element.params.get(param)
}

#[test]
fn open_v12_deck_lifting_a_pack_list_adds_no_history_version() {
    let data = data_dir();
    let (path, versions, frontier) = v12_file_with_pack_list(data.path());
    let mut s = session(data.path(), "en");
    ok(s.open(&path), "open");

    // Lifted with the deck's own registry, after the upgrade.
    let deck = s.deck();
    let list = param(deck, "l1", "etapes");
    let binding = ListBinding::from_value(list).unwrap_or_else(|| panic!("etapes is not a binding: {list}"));
    assert_that!(table_rows(deck, &binding.data)).is_equal_to(vec!["a", "b"]);
    let sources = s.sources_for_tests();
    assert_that!(sources.needs_upgrade()).is_false();
    // Neither lift is a user edit: same History versions and authors, nothing for tags.
    assert_that!(labelled(sources)).is_equal_to(versions);
    assert_that!(sources.replica().changed_outside_tags_since(&frontier)).is_false();
    let snapshot = s.snapshot();
    assert_that!(snapshot.dirty).is_true();
    assert_that!(snapshot.can_undo).is_false();
}
