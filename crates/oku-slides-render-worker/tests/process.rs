//! Le travailleur dans un vrai sous-processus : bornes et relance.
#![expect(clippy::panic, reason = "test helpers fail through panic!, out of reach of allow-panic-in-tests")]

use std::collections::BTreeMap;
use std::path::PathBuf;

use oku_slides_i18n::Localizer;
use oku_slides_platform::RenderLaunch;
use oku_slides_platform::config::RenderSettings;
use std::sync::Arc;

use oku_slides_core::{PackKind, WidgetRegistry, tokens::theme_layer};
use oku_slides_render::{
    Fonts, PackSet, PackWidgets, RenderErrorKind, Renderer, builtin_component_defaults, builtin_pack_set,
    builtin_registry,
};
use oku_slides_render_worker::RenderWorker;
use speculoos::prelude::*;

// `cfg(test)` : les règles des tests (`expect` permis) valent dans ce module partagé.
#[cfg(test)]
#[path = "../src/test_packs.rs"]
mod test_packs;

fn launch() -> RenderLaunch {
    RenderLaunch::Process { program: PathBuf::from(env!("CARGO_BIN_EXE_oku-slides-render-worker")) }
}

fn settings(timeout_ms: u64, memory_mib: u64) -> RenderSettings {
    RenderSettings {
        timeout_ms,
        probe_budget_ms: timeout_ms,
        memory_mib,
        max_frame_mib: 256,
        max_widget_kib: 256,
        max_widgets: 64,
        max_guide_chars: 4000,
        data_timeout_ms: 120_000,
        data_memory_mib: 4096,
        query_timeout_ms: 30_000,
        query_memory_mib: 4096,
    }
}

fn worker(timeout_ms: u64, memory_mib: u64) -> RenderWorker {
    RenderWorker::new(launch(), settings(timeout_ms, memory_mib))
}

/// Le registre d'un emplacement sans pack.
fn empty() -> Arc<WidgetRegistry> {
    Arc::new(WidgetRegistry::default())
}

#[cfg(test)]
fn roadmap() -> oku_slides_core::Deck {
    oku_slides_core::Deck::from_json(include_str!("../../../fixtures/roadmap.json")).unwrap()
}

#[test]
fn process_render_is_identical_to_in_memory_render() {
    let l = Localizer::new(Some("fr"));
    let mut local = Renderer::with_builtins(Fonts::default()).unwrap();
    local.set_language(&l).unwrap();
    // La maquette est en `papier` : la même couche (défauts des packs intégrés, puis
    // `papier`) est posée au travailleur par `SetTheme`.
    let papier = include_str!("../../../typst/oku-slides/themes/papier.json");
    let papier: serde_json::Value = serde_json::from_str(papier).unwrap();
    let packs = builtin_component_defaults().unwrap();
    let tokens = Some(theme_layer(packs.iter().map(|(ns, d)| (ns, d.clone())), papier["tokens"].as_object()));
    local.set_theme(tokens.clone()).unwrap();
    let expected = local.render(&roadmap(), &BTreeMap::new()).unwrap();
    let w = worker(30_000, 4096);
    let mut s = w.slot(&Fonts::default(), &l, empty()).unwrap();
    // Les mêmes packs intégrés : `base` et `essentiel`.
    s.set_widgets(&builtin_pack_set().unwrap(), builtin_registry(&Fonts::default()).unwrap()).unwrap();
    s.set_theme(tokens.as_ref()).unwrap();
    let got = s.render(&roadmap(), &BTreeMap::new(), false).unwrap();
    assert_that!(got.page_count()).is_equal_to(expected.page_count());
    for i in 0..expected.page_count() {
        assert_that!(got.svg(i).unwrap()).is_equal_to(expected.svg(i).unwrap());
    }
    assert_that!(serde_json::to_value(got.layout()).unwrap())
        .is_equal_to(serde_json::to_value(expected.layout()).unwrap());
}

/// `SetWidgets` du pack `id` au seul fichier `name` : l'erreur du travailleur.
fn set_widgets_error(w: &RenderWorker, id: &str, name: &str, source: &str) -> RenderErrorKind {
    let l = Localizer::new(Some("fr"));
    let mut s = w.slot(&Fonts::default(), &l, empty()).unwrap_or_else(|e| panic!("{e}"));
    let pack = PackWidgets::new(id, test_packs::ns(id), PackKind::Widgets, test_packs::files(&[(name, source)]))
        .unwrap_or_else(|e| panic!("{e}"));
    s.set_widgets(&PackSet::new(vec![pack.clone()]).unwrap_or_else(|e| panic!("{e}")), empty())
        .map_or_else(|e| e.kind(), |()| panic!("SetWidgets a réussi"))
}

#[test]
fn process_set_widgets_that_loops_times_out() {
    // Le délai borne aussi le lancement du processus et l'ouverture de
    // l'emplacement : 500 ms n'y suffisent pas toujours. La boucle dure bien plus.
    let w = worker(3_000, 4096);
    let kind = set_widgets_error(&w, "boucle", "boucle", test_packs::LOOP_ON_IMPORT);
    assert_that!(kind).is_equal_to(RenderErrorKind::Timeout);
}

#[test]
fn process_set_widgets_that_allocates_is_stopped_out_of_memory() {
    let w = worker(60_000, 300);
    let kind = set_widgets_error(&w, "gros", "gros", test_packs::ALLOCATE);
    assert_that!(kind).is_equal_to(RenderErrorKind::OutOfMemory);
}

#[test]
fn process_killed_at_rest_is_restarted_without_error() {
    let w = worker(30_000, 4096);
    let l = Localizer::new(Some("fr"));
    let mut s = w.slot(&Fonts::default(), &l, empty()).unwrap();
    s.render(&roadmap(), &BTreeMap::new(), false).unwrap();
    w.kill_for_test();
    // Mort au repos : la requête suivante relance un travailleur, sans erreur (t-340).
    assert_that!(s.render(&roadmap(), &BTreeMap::new(), false).map(|c| c.page_count()).unwrap()).is_greater_than(0);
}

#[test]
fn process_killed_at_rest_does_not_blame_the_slot_pack() {
    let w = worker(30_000, 4096);
    let l = Localizer::new(Some("fr"));
    let pack = PackWidgets::new("vide", test_packs::ns("vide"), PackKind::Widgets, BTreeMap::new()).unwrap();
    let registry = w.probe_pack(&pack).unwrap().registry;
    let mut s = w.slot(&Fonts::default(), &l, empty()).unwrap();
    s.set_widgets(&PackSet::new(vec![pack.clone()]).unwrap_or_else(|e| panic!("{e}")), registry).unwrap();
    s.render(&roadmap(), &BTreeMap::new(), false).unwrap();
    w.kill_for_test();
    s.render(&roadmap(), &BTreeMap::new(), false).unwrap();
    assert_that!(w.is_faulty(&pack)).is_false();
}

#[test]
fn process_probe_pack_with_a_file_that_allocates_gives_a_diagnostic_and_accuses_nothing() {
    let w = worker(60_000, 300);
    let pack = PackWidgets::new(
        "gros",
        test_packs::ns("gros"),
        PackKind::Widgets,
        test_packs::files(&[("gros", test_packs::ALLOCATE)]),
    )
    .unwrap();
    let probe = w.probe_pack(&pack).unwrap();
    let gros = oku_slides_core::WidgetFile::parse("gros").unwrap();
    assert_that!(probe.files[&gros].is_valid()).is_false();
    assert_that!(probe.pack).is_none();
    assert_that!(w.is_faulty(&pack)).is_false();
}

#[cfg(test)]
#[path = "../src/test_documents.rs"]
mod test_documents;

/// The test's own spinning hook, read by a debug worker only (t-1755).
const SPIN_HOOK: &str = "OKU_SLIDES_TEST_EXTRACT_SPIN_MS";
/// The test's own allocating hook, read by a debug worker only (t-1755).
const ALLOC_HOOK: &str = "OKU_SLIDES_TEST_EXTRACT_ALLOC_MIB";

/// Runs the test `name` of this binary again with `hook` set to `value`, which the workers it
/// starts inherit; the test body runs there, as `hook` is set. No test sets an environment
/// variable in its own process.
fn rerun_with(name: &str, hook: &str, value: &str) {
    let exe = std::env::current_exe().unwrap_or_else(|e| panic!("this test binary: {e}"));
    let out = std::process::Command::new(exe)
        .args(["--exact", name, "--nocapture", "--test-threads", "1"])
        .env(hook, value)
        .output()
        .unwrap_or_else(|e| panic!("rerun of {name}: {e}"));
    let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    assert!(out.status.success() && text.contains("1 passed"), "{name} under {hook}={value}:\n{text}");
}

/// The processes whose parent is this one.
fn children() -> Vec<u32> {
    use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System};
    let mut sys = System::new();
    sys.refresh_processes_specifics(ProcessesToUpdate::All, true, ProcessRefreshKind::nothing());
    let me = Pid::from_u32(std::process::id());
    sys.processes().values().filter(|p| p.parent() == Some(me)).map(|p| p.pid().as_u32()).collect()
}

fn extract_docx(w: &RenderWorker) -> Result<oku_slides_core::knowledge::Extracted, oku_slides_render::RenderError> {
    let doc = test_documents::docx_two_images();
    let (limits, read) = (test_documents::limits(), test_documents::read());
    let kind = oku_slides_core::knowledge::DocumentType::Docx;
    w.extract_document(&doc, kind, &limits, &read, test_documents::TOKEN)
        .map(|r| r.unwrap_or_else(|e| panic!("refused: {e}")))
}

#[test]
fn extract_roundtrip_markdown_and_images_in_a_child() {
    let out = extract_docx(&worker(30_000, 4096)).unwrap();
    let lens: Vec<usize> = out.images.iter().map(|i| i.bytes.len()).collect();
    let expected = [test_documents::png(2, 2).len(), test_documents::png(3, 1).len()];
    assert_that!(lens).is_equal_to(expected.to_vec());
    assert_that!(out.markdown.as_str()).contains(format!("](oku-image-{}-1)", test_documents::TOKEN).as_str());
}

#[test]
fn extract_after_worker_restart_works() {
    let w = worker(30_000, 4096);
    let first = extract_docx(&w).unwrap();
    w.kill_for_test();
    assert_that!(extract_docx(&w).unwrap()).is_equal_to(first);
}

/// The worker spins 60 s before extracting; the 2 s timeout kills it.
#[test]
fn extract_timeout_kills_and_reports() {
    if std::env::var_os(SPIN_HOOK).is_none() {
        return rerun_with("extract_timeout_kills_and_reports", SPIN_HOOK, "60000");
    }
    let w = worker(2_000, 4096);
    // Start the worker first: the timeout also bounds its launch.
    w.slot(&Fonts::default(), &Localizer::new(Some("fr")), empty()).unwrap();
    let pids = children();
    assert_that!(pids.is_empty()).is_false();
    let started = std::time::Instant::now();
    let err = extract_docx(&w).unwrap_err();
    // 2 s of CPU time; the wall time grows with the machine's load (t-2122), far below 60 s.
    assert_that!(started.elapsed()).is_less_than(std::time::Duration::from_secs(30));
    assert_that!(err.kind()).is_equal_to(RenderErrorKind::Timeout);
    let left = children();
    assert_that!(pids.iter().any(|p| left.contains(p))).is_false();
}

/// The worker allocates 1 MiB every 5 ms before extracting, past its 256 MiB.
///
/// Best-effort on macOS, where the bound is an RSS watchdog: `.config/nextest.toml` retries it.
#[test]
fn extract_memory_limit_reports() {
    if std::env::var_os(ALLOC_HOOK).is_none() {
        return rerun_with("extract_memory_limit_reports", ALLOC_HOOK, "4096");
    }
    let err = extract_docx(&worker(60_000, 256)).unwrap_err();
    assert_that!(err.kind()).is_equal_to(RenderErrorKind::OutOfMemory);
}

/// → the sandboxed worker (sandbox-exec on macOS) opens a base from the store's folder the host
/// named in its Hello, and answers its rows.
#[cfg(target_os = "macos")]
#[test]
fn worker_reads_base_through_sandbox() {
    use oku_slides_data::{Data, DataCell, Source};
    use oku_slides_platform::bases::BaseStore;
    use oku_slides_platform::storage::Storage;
    use oku_slides_render_worker::DataWorker;

    let dir = tempfile::tempdir().unwrap();
    let store = BaseStore::new(Storage::local().unwrap(), dir.path(), 1 << 30).unwrap();
    let (table, file) = oku_slides_data::test_support::based_table(3, 2);
    store.adopt(file.path(), 1 << 30).unwrap();
    let data = Data { name: "sales".into(), label: None, inline: false, source: Source::Manual(table) };
    let worker = DataWorker::new(launch(), &settings(30_000, 4096), store);

    let read = worker.read(&data, None, 0..3, 100).unwrap().unwrap();

    // Header, then the three rows; row 2's second column is 2 × 1000 + 1 (`based_table`).
    assert_that!(read.dataset.source).has_length(4);
    assert_that!(read.dataset.source[3][1].clone()).is_equal_to(DataCell::Number(2001.0));
}

/// → a query past `query_timeout_ms` fails with `QueryTimeout` in its own worker, while a render
/// runs to the end meanwhile (t-1774).
#[test]
fn slow_query_times_out_without_blocking_render() {
    use oku_slides_data::{Data, DataErrorKind, Source};
    use oku_slides_platform::bases::BaseStore;
    use oku_slides_platform::storage::Storage;
    use oku_slides_render_worker::DataWorker;

    let dir = tempfile::tempdir().unwrap();
    let store = BaseStore::new(Storage::local().unwrap(), dir.path(), 1 << 30).unwrap();
    let (table, file) = oku_slides_data::test_support::based_table(SLOW_ROWS, 2);
    store.adopt(file.path(), 1 << 30).unwrap();
    let data = Arc::new(Data { name: "t".into(), label: None, inline: false, source: Source::Manual(table) });
    let mut settings = settings(30_000, 4096);
    settings.query_timeout_ms = 3_000;
    let queries = DataWorker::query(launch(), &settings, store);
    let sql = "SELECT count(*) AS n FROM t a CROSS JOIN t b \
        WHERE regexp_matches(concat(a.C0, 'x', b.C1), '^(1|2)+[0-9]*x.*9') \
        OR regexp_matches(concat(b.C0, 'y', a.C1), '^(3|4)+[0-9]*y.*8') \
        OR regexp_matches(concat(a.C1, 'z', b.C0), '^(5|6)+[0-9]*z.*7') \
        OR regexp_matches(concat(b.C1, 'w', a.C0), '^(7|8)+[0-9]*w.*6')";
    let query = oku_slides_data::sql::parse_query(sql).unwrap().for_engine().unwrap();

    let slow = std::thread::spawn(move || queries.run_query(&query, &[("t".to_owned(), data)]));
    let w = worker(30_000, 4096);
    let l = Localizer::new(Some("fr"));
    let mut s = w.slot(&Fonts::default(), &l, empty()).unwrap();
    let pages = s.render(&roadmap(), &BTreeMap::new(), false).unwrap().page_count();
    let still_running = !slow.is_finished();
    let refused = slow.join().unwrap().unwrap();

    assert_that!(pages).is_greater_than(0);
    assert_that!(still_running).is_true();
    assert_that!(refused.map(|_| ()).map_err(|e| e.kind())).is_err_containing(DataErrorKind::QueryTimeout);
}

/// Rows of the slow query's input. Its self cross join with four regex tests runs about 9 s
/// unloaded in under 1 GiB; a join of joins would hit the memory bound before the timeout.
const SLOW_ROWS: usize = 10_000;
