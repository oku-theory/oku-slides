//! The worker's memory stays bounded across renders of differing decks (t-2092).
//!
//! Typst's memo cache is global and the worker lives on: before t-2090 evicted it
//! after each compile, every past render's layouts stayed, about 250 MiB more per
//! differing 10-slide deck here, and adopting new pack versions passed the memory
//! limit. Eight differing decks in one worker, under its memory limit, must all
//! render without the worker being killed or restarted. Without the eviction the
//! worker passed the limit at the sixth render (`OutOfMemory`).

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;

use oku_slides_core::kinds::{base, essentiel};
use oku_slides_core::{Deck, WidgetRegistry, tokens::theme_layer};
use oku_slides_i18n::Localizer;
use oku_slides_platform::RenderLaunch;
use oku_slides_platform::config::RenderSettings;
use oku_slides_render::{Fonts, builtin_component_defaults, builtin_pack_set, builtin_registry};
use oku_slides_render_worker::RenderWorker;
use serde_json::{Value, json};
use speculoos::prelude::*;

/// Above one render's peak (under 900 MiB), below what eight renders keep without eviction.
const MEMORY_MIB: u64 = 1536;
const RENDERS: usize = 8;
const SLIDES: usize = 10;

fn settings() -> RenderSettings {
    RenderSettings {
        timeout_ms: 60_000,
        probe_budget_ms: 60_000,
        memory_mib: MEMORY_MIB,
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

fn para(t: &str) -> Value {
    json!({ "runs": [{ "t": t }] })
}

/// A synthetic deck of card columns above a text, its every text marked by `n`.
#[cfg(test)]
fn deck(n: usize) -> Deck {
    let slides: Vec<Value> = (0..SLIDES)
        .map(|i| {
            let cards: Vec<Value> = (0..3)
                .map(|c| {
                    json!({ "id": format!("c{i}-{c}"), "kind": base::CARD, "params": {
                        "title": format!("Card {n}.{i}.{c}"),
                        "body": [para(&format!("Version {n}: teams ship weekly, slide {i} card {c}."))] } })
                })
                .collect();
            json!({ "id": format!("s{i}"), "kind": essentiel::CONTENT, "params": {
                "title": format!("Render {n}, slide {i}"),
                "blocks": [
                    { "id": format!("k{i}"), "kind": base::STACK,
                      "params": { "layout": "columns", "gap": "md", "children": cards } },
                    { "id": format!("t{i}"), "kind": base::TEXT,
                      "params": { "body": [para(&format!("Closing note {n}.{i}."))] } }
                ] } })
        })
        .collect();
    Deck::from_json(&json!({ "slides": slides }).to_string()).unwrap()
}

#[test]
fn worker_renders_differing_decks_under_its_memory_limit() {
    let program = PathBuf::from(env!("CARGO_BIN_EXE_oku-slides-render-worker"));
    let worker = RenderWorker::new(RenderLaunch::Process { program }, settings());
    let l = Localizer::new(Some("en"));
    let fonts = Fonts::default();
    let mut slot = worker.slot(&fonts, &l, Arc::new(WidgetRegistry::default())).unwrap();
    slot.set_widgets(&builtin_pack_set().unwrap(), builtin_registry(&fonts).unwrap()).unwrap();
    let papier: Value = serde_json::from_str(include_str!("../../../../typst/oku-slides/themes/papier.json")).unwrap();
    let packs = builtin_component_defaults().unwrap();
    slot.set_theme(Some(&theme_layer(packs.iter().map(|(ns, d)| (ns, d.clone())), papier["tokens"].as_object())))
        .unwrap();

    // The worker started with the slot; the same process must serve every render.
    let pid = worker.worker_pid_for_test();
    assert_that!(pid).is_some();
    for n in 0..RENDERS {
        let pages = slot.render(&deck(n), &BTreeMap::new(), false).map(|c| c.page_count());
        asserting(&format!("render {n}")).that(&pages.map_err(|e| e.kind())).is_ok_containing(SLIDES);
        asserting(&format!("worker after render {n}")).that(&worker.worker_pid_for_test()).is_equal_to(pid);
    }
}
