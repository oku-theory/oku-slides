//! A render starved of CPU past its timeout is not killed: the bound counts CPU time (t-2122).
//!
//! A replay start failed with a timeout while other processes loaded the machine: the request
//! needed about one CPU-second, but the timeout measured wall time only. Here the test stops
//! the worker (`SIGSTOP`) for three times the timeout while a render waits, then resumes it.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use oku_slides_core::{Deck, WidgetRegistry, tokens::theme_layer};
use oku_slides_i18n::Localizer;
use oku_slides_platform::RenderLaunch;
use oku_slides_platform::config::RenderSettings;
use oku_slides_render::{Fonts, builtin_component_defaults, builtin_pack_set, builtin_registry};
use oku_slides_render_worker::RenderWorker;
use speculoos::prelude::*;

const TIMEOUT_MS: u64 = 2_000;

/// The synthetic roadmap fixture, its client named `client`.
#[cfg(test)]
fn deck(client: &str) -> Deck {
    let json = include_str!("../../../../fixtures/roadmap.json").replace("\"Acme\"", &format!("\"{client}\""));
    Deck::from_json(&json).unwrap()
}

fn settings() -> RenderSettings {
    RenderSettings {
        timeout_ms: TIMEOUT_MS,
        probe_budget_ms: TIMEOUT_MS,
        memory_mib: 4096,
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

#[cfg(test)]
fn signal(pid: u32, sig: libc::c_int) {
    let pid = libc::pid_t::try_from(pid).unwrap();
    // SAFETY: `kill` only sends a signal to the worker this test started.
    #[expect(unsafe_code, reason = "kill(2): system call with no safe wrapper")]
    let sent = unsafe { libc::kill(pid, sig) };
    assert_that!(sent).is_equal_to(0);
}

#[test]
fn render_stopped_past_its_timeout_then_resumed_succeeds() {
    let program = PathBuf::from(env!("CARGO_BIN_EXE_oku-slides-render-worker"));
    let worker = RenderWorker::new(RenderLaunch::Process { program }, settings());
    let l = Localizer::new(Some("fr"));
    let fonts = Fonts::default();
    let mut slot = worker.slot(&fonts, &l, Arc::new(WidgetRegistry::default())).unwrap();
    slot.set_widgets(&builtin_pack_set().unwrap(), builtin_registry(&fonts).unwrap()).unwrap();
    // The fixture is in `papier`: the built-in packs' defaults, then its tokens.
    let papier: serde_json::Value =
        serde_json::from_str(include_str!("../../../../typst/oku-slides/themes/papier.json")).unwrap();
    let packs = builtin_component_defaults().unwrap();
    slot.set_theme(Some(&theme_layer(packs.iter().map(|(ns, d)| (ns, d.clone())), papier["tokens"].as_object())))
        .unwrap();
    let pages = slot.render(&deck("Acme"), &BTreeMap::new(), false).unwrap().page_count();
    let pid = worker.worker_pid_for_test().expect("a worker subprocess");

    signal(pid, libc::SIGSTOP);
    let resume = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(3 * TIMEOUT_MS));
        signal(pid, libc::SIGCONT);
    });
    let rendered = slot.render(&deck("Globex"), &BTreeMap::new(), false).map(|c| c.page_count());
    resume.join().unwrap();

    assert_that!(rendered.map_err(|e| e.kind())).is_ok_containing(pages);
    assert_that!(worker.worker_pid_for_test()).is_equal_to(Some(pid));
}
