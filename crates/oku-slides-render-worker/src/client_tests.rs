use std::collections::BTreeMap;

use oku_slides_core::{PackKind, WidgetRegistry};
use oku_slides_i18n::Localizer;
use oku_slides_platform::RenderLaunch;
use oku_slides_platform::config::RenderSettings;
use oku_slides_render::{BuiltinPack, Fonts, PackSet, PackWidgets, RenderErrorKind};
use speculoos::prelude::*;

use super::*;
use crate::test_packs::{LOOP_ON_IMPORT, QUOTE, deck_of, files, looping_deck, looping_layouts, ns, tiny_deck};
use crate::{PackProbe, RemoteCompiled};

fn worker(timeout_ms: u64) -> RenderWorker {
    RenderWorker::new(
        RenderLaunch::InProcess,
        RenderSettings {
            timeout_ms,
            probe_budget_ms: timeout_ms,
            memory_mib: 4096,
            max_frame_mib: 64,
            max_widget_kib: 256,
            max_widgets: 64,
            max_guide_chars: 4000,
            data_timeout_ms: 120_000,
            data_memory_mib: 4096,
            query_timeout_ms: 30_000,
            query_memory_mib: 4096,
        },
    )
}

/// Le registre d'un emplacement sans pack.
fn empty() -> Arc<WidgetRegistry> {
    Arc::new(WidgetRegistry::default())
}

fn slot(w: &RenderWorker) -> RenderSlot {
    w.slot(&Fonts::default(), &Localizer::new(Some("fr")), empty()).unwrap()
}

#[test]
fn worker_is_started_by_its_first_slot_only() {
    let w = worker(10_000);
    assert_that!(w.is_started()).is_false();
    let _slot = slot(&w);
    assert_that!(w.is_started()).is_true();
}

#[test]
fn handles_are_send_and_worker_is_sync() {
    fn send<T: Send>() {}
    fn sync<T: Sync>() {}
    send::<RenderWorker>();
    sync::<RenderWorker>();
    send::<RenderSlot>();
    send::<RemoteCompiled>();
}

#[test]
fn slot_render_then_svg_returns_svg() {
    let w = worker(10_000);
    let mut s = slot(&w);
    let c = s.render(&tiny_deck(), &BTreeMap::new(), false).unwrap();
    assert_that!(c.svg(0).unwrap()).starts_with("<svg");
}

#[test]
fn a_failed_linted_render_leaves_no_lint_to_the_next_plain_render() {
    let w = worker(300);
    let pack = looping_layouts();
    let registry = w.probe_pack(&pack).unwrap().registry;
    let mut s = slot(&w);
    s.set_widgets(&PackSet::new(vec![pack.clone()]).unwrap(), registry).unwrap();
    let deck = looping_deck();
    assert_that!(s.render(&deck, &BTreeMap::new(), true).unwrap_err().kind()).is_equal_to(RenderErrorKind::Timeout);
    // Refused before any request (the pack is disabled): its lint is not left for the next render.
    assert_that!(s.render(&deck, &BTreeMap::new(), true).unwrap_err().kind())
        .is_equal_to(RenderErrorKind::PackDisabled);
    s.set_widgets(&PackSet::new(Vec::new()).unwrap(), empty()).unwrap();
    assert_that!(s.render(&tiny_deck(), &BTreeMap::new(), false).unwrap().lint()).is_none();
    assert_that!(s.render(&tiny_deck(), &BTreeMap::new(), true).unwrap().lint()).is_some();
}

#[test]
fn set_widgets_that_loops_marks_pack_faulty() {
    let w = worker(300);
    let pack =
        PackWidgets::new("boucle", ns("boucle"), PackKind::Widgets, files(&[("boucle", LOOP_ON_IMPORT)])).unwrap();
    let mut s = slot(&w);
    let err = s.set_widgets(&PackSet::new(vec![pack.clone()]).unwrap(), empty()).unwrap_err();
    assert_that!(err.kind()).is_equal_to(RenderErrorKind::Timeout);
    assert_that!(w.is_faulty(&pack)).is_true();
}

/// Un emplacement qui porte les packs intégrés n'accuse aucun pack : l'échec peut venir du
/// contenu `base` ou `essentiel` du deck ; la session tranche par son rendu témoin.
#[test]
fn set_widgets_that_loops_beside_both_builtins_marks_no_pack_faulty() {
    let w = worker(300);
    let (base, essentiel) = (BuiltinPack::Base.widgets().unwrap(), BuiltinPack::Essentiel.widgets().unwrap());
    let looping =
        PackWidgets::new("boucle", ns("boucle"), PackKind::Widgets, files(&[("boucle", LOOP_ON_IMPORT)])).unwrap();
    let mut s = slot(&w);
    let set = PackSet::new(vec![base.clone(), essentiel.clone(), looping.clone()]).unwrap();
    let err = s.set_widgets(&set, empty()).unwrap_err();
    let faulty = (w.is_faulty(&looping), w.is_faulty(&base), w.is_faulty(&essentiel));
    assert_that!((err.kind(), faulty)).is_equal_to((RenderErrorKind::Timeout, (false, false, false)));
}

/// Un pack que le prédicat dit de confiance (espace de noms `base`, version livrée) et qui
/// dépasse le délai : un délai d'1 ms ferait échouer l'ouverture même de l'emplacement.
fn looping_trusted_base() -> PackWidgets {
    let base = BuiltinPack::Base.widgets().unwrap();
    PackWidgets::new(base.id(), base.namespace().clone(), PackKind::Widgets, files(&[("boucle", LOOP_ON_IMPORT)]))
        .unwrap()
}

#[test]
fn a_bounded_failure_with_trusted_base_alone_marks_nothing_faulty() {
    let w = worker(300);
    let trusted = looping_trusted_base();
    let mut s = slot(&w);
    let set = PackSet::new(vec![trusted.clone()]).unwrap();
    let err = s.set_widgets(&set, empty()).unwrap_err();
    assert_that!((err.kind(), w.is_faulty(&trusted))).is_equal_to((RenderErrorKind::Timeout, false));
}

#[test]
fn a_bounded_failure_with_both_builtins_alone_marks_nothing_faulty() {
    let w = worker(300);
    let (trusted, essentiel) = (looping_trusted_base(), BuiltinPack::Essentiel.widgets().unwrap());
    let mut s = slot(&w);
    let set = PackSet::new(vec![trusted.clone(), essentiel.clone()]).unwrap();
    let err = s.set_widgets(&set, empty()).unwrap_err();
    let faulty = (w.is_faulty(&trusted), w.is_faulty(&essentiel));
    assert_that!((err.kind(), faulty)).is_equal_to((RenderErrorKind::Timeout, (false, false)));
}

#[test]
fn mark_faulty_marks_an_untrusted_pack_but_never_a_trusted_one() {
    let w = worker(300);
    let base = BuiltinPack::Base.widgets().unwrap();
    let other = PackWidgets::new("autre", ns("autre"), PackKind::Widgets, files(&[("quote", QUOTE)])).unwrap();
    w.mark_faulty(&base);
    w.mark_faulty(&other);
    assert_that!((w.is_faulty(&base), w.is_faulty(&other))).is_equal_to((false, true));
}

/// Un `base` modifié (une autre version, hors `versions.txt`) dont un widget boucle au chargement.
fn looping_edited_base() -> PackWidgets {
    let base = BuiltinPack::Base.widgets().unwrap();
    PackWidgets::new("modifie", base.namespace().clone(), PackKind::Widgets, files(&[("boucle", LOOP_ON_IMPORT)]))
        .unwrap()
}

/// t-1053 : seul dans l'emplacement, un `base` modifié n'est jamais accusé.
#[test]
fn a_bounded_failure_with_an_edited_base_alone_marks_nothing_faulty() {
    let w = worker(300);
    let edited = looping_edited_base();
    let mut s = slot(&w);
    let err = s.set_widgets(&PackSet::new(vec![edited.clone()]).unwrap(), empty()).unwrap_err();
    assert_that!((err.kind(), w.is_faulty(&edited))).is_equal_to((RenderErrorKind::Timeout, false));
}

#[test]
fn mark_faulty_never_marks_an_edited_base() {
    let w = worker(300);
    let edited = looping_edited_base();
    w.mark_faulty(&edited);
    assert_that!(w.is_faulty(&edited)).is_false();
}

#[test]
fn render_with_looping_widget_times_out_then_is_disabled_without_retry() {
    let w = worker(300);
    let pack = looping_layouts();
    let registry = w.probe_pack(&pack).unwrap().registry;
    let mut s = slot(&w);
    s.set_widgets(&PackSet::new(vec![pack.clone()]).unwrap(), registry).unwrap();
    let deck = looping_deck();
    assert_that!(s.render(&deck, &BTreeMap::new(), false).unwrap_err().kind()).is_equal_to(RenderErrorKind::Timeout);
    let started = std::time::Instant::now();
    assert_that!(s.render(&deck, &BTreeMap::new(), false).unwrap_err().kind())
        .is_equal_to(RenderErrorKind::PackDisabled);
    assert_that!(started.elapsed()).is_less_than(std::time::Duration::from_millis(100));
}

#[test]
fn dropping_remote_compiled_releases_its_generation() {
    let w = worker(10_000);
    let mut s = slot(&w);
    let first = s.render(&tiny_deck(), &BTreeMap::new(), false).unwrap();
    let generation = first.generation;
    drop(first);
    let second = s.render(&tiny_deck(), &BTreeMap::new(), false).unwrap();
    // La génération libérée n'est plus servie.
    let mut stale = second.clone_handle_for_test();
    stale.generation = generation;
    assert_that!(stale.svg(0).unwrap_err().kind()).is_equal_to(RenderErrorKind::Stale);
}

/// Relance le travailleur `InProcess` (un fil ne se tue pas) : la sonde d'un
/// fichier qui boucle (propre à `id`, hors cache) dépasse le délai et
/// abandonne la connexion, sans accuser de pack.
fn force_restart(w: &RenderWorker, id: &str) {
    let source = format!("{LOOP_ON_IMPORT}// {id}\n");
    let pack = PackWidgets::new(id, ns(id), PackKind::Widgets, files(&[("boucle", &source)])).unwrap();
    let probe = w.probe_pack(&pack).unwrap();
    assert_that!(probe.files[&wf("boucle")].diagnostics[0].message.as_str()).contains("took more than");
}

#[test]
fn remote_compiled_of_previous_worker_is_stale_and_its_release_is_dropped() {
    let w = worker(3_000);
    let mut s = slot(&w);
    let first = s.render(&tiny_deck(), &BTreeMap::new(), false).unwrap();
    let old = first.clone_handle_for_test();
    force_restart(&w, "boucle-a");
    // Le travailleur neuf repart de la même génération que `first`.
    let second = s.render(&tiny_deck(), &BTreeMap::new(), false).unwrap();
    assert_that!(second.generation).is_equal_to(old.generation);
    drop(first);
    // Le `Release` de `first` ne libère pas `second`.
    assert_that!(second.svg(0).unwrap()).starts_with("<svg");
    force_restart(&w, "boucle-b");
    assert_that!(old.svg(0).unwrap_err().kind()).is_equal_to(RenderErrorKind::Stale);
    // Sans appel : le lien abandonné n'a pas été relancé.
    assert_that!(w.link().connected()).is_false();
}

#[test]
fn remote_reference_of_previous_worker_is_stale() {
    // A real Office2Pdf render: a loaded Windows runner took over 3 s; the app uses 10 s (t-1528).
    let w = worker(10_000);
    let pptx = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../fixtures/import/libreoffice.pptx")).unwrap();
    let old = w.reference(&crate::ReferenceWitness::Office2Pdf, &pptx, &Fonts::default(), None).unwrap();
    force_restart(&w, "boucle-r");
    assert_that!(old.png(0, 480).unwrap_err().kind()).is_equal_to(RenderErrorKind::Stale);
}

#[test]
fn set_widgets_with_faulty_pack_is_disabled_without_call() {
    let w = worker(3_000);
    let pack =
        PackWidgets::new("boucle", ns("boucle"), PackKind::Widgets, files(&[("boucle", LOOP_ON_IMPORT)])).unwrap();
    let mut s = slot(&w);
    let base = empty();
    assert_that!(s.set_widgets(&PackSet::new(vec![pack.clone()]).unwrap(), base.clone()).unwrap_err().kind())
        .is_equal_to(RenderErrorKind::Timeout);
    force_restart(&w, "boucle-b");
    assert_that!(s.set_widgets(&PackSet::new(vec![pack.clone()]).unwrap(), base).unwrap_err().kind())
        .is_equal_to(RenderErrorKind::PackDisabled);
    // Sans appel : le lien abandonné n'a pas été relancé.
    assert_that!(w.link().connected()).is_false();
}

#[test]
fn dropped_slot_is_forgotten_with_its_assets() {
    let w = worker(10_000);
    let mut s = slot(&w);
    let id = s.id;
    let asset = "00ff".to_owned();
    drop(s.render(&tiny_deck(), &BTreeMap::from([(asset.clone(), vec![1, 2, 3])]), false).unwrap());
    assert_that!(w.link().sent_assets.contains(&asset)).is_true();
    drop(s);
    // Une requête suivante envoie `CloseSlot`.
    let _other = slot(&w);
    let link = w.link();
    assert_that!(link.state.slots.contains_key(&id)).is_false();
    assert_that!(link.sent_assets.contains(&asset)).is_false();
}

fn worker_with(timeout_ms: u64, max_widgets: usize) -> RenderWorker {
    let settings = RenderSettings {
        timeout_ms,
        probe_budget_ms: timeout_ms,
        memory_mib: 4096,
        max_frame_mib: 64,
        max_widget_kib: 256,
        max_widgets,
        max_guide_chars: 4000,
        data_timeout_ms: 120_000,
        data_memory_mib: 4096,
        query_timeout_ms: 30_000,
        query_memory_mib: 4096,
    };
    RenderWorker::new(RenderLaunch::InProcess, settings)
}

/// Un travailleur au délai `timeout_ms` dont le budget de sonde est épuisé
/// d'emblée : un seul fichier exécuté par appel, quelle que soit la durée réelle.
fn worker_without_budget(timeout_ms: u64) -> RenderWorker {
    let settings = RenderSettings {
        timeout_ms,
        probe_budget_ms: 0,
        memory_mib: 4096,
        max_frame_mib: 64,
        max_widget_kib: 256,
        max_widgets: 64,
        max_guide_chars: 4000,
        data_timeout_ms: 120_000,
        data_memory_mib: 4096,
        query_timeout_ms: 30_000,
        query_memory_mib: 4096,
    };
    RenderWorker::new(RenderLaunch::InProcess, settings)
}

/// Les fichiers non sondés de `probe`, par nom.
fn unprobed(probe: &PackProbe) -> Vec<&str> {
    probe.unprobed.iter().map(oku_slides_core::WidgetFile::as_str).collect()
}

fn wf(name: &str) -> oku_slides_core::WidgetFile {
    oku_slides_core::WidgetFile::parse(name).unwrap()
}

#[test]
fn probe_pack_keeps_the_valid_widgets_and_reports_the_broken_one() {
    let w = worker(10_000);
    let pack = PackWidgets::new(
        "mixte",
        ns("mixte"),
        PackKind::Widgets,
        files(&[("quote", QUOTE), ("casse", "#let widget = (")]),
    )
    .unwrap();
    let probe = w.probe_pack(&pack).unwrap();
    assert_that!(probe.files[&wf("quote")].is_valid()).is_true();
    assert_that!(probe.files[&wf("casse")].is_valid()).is_false();
    assert_that!(probe.registry.get("mixte/quote")).is_some();
    let kept = probe.pack.unwrap();
    assert_that!(kept.files().keys().cloned().collect::<Vec<_>>()).is_equal_to(vec![wf("quote")]);
}

#[test]
fn probe_pack_alternating_two_packs_with_the_same_names_keeps_both_probes() {
    let w = worker(10_000);
    let a = PackWidgets::new("a", ns("a"), PackKind::Widgets, files(&[("quote", &format!("{QUOTE}// a\n"))])).unwrap();
    let b = PackWidgets::new("b", ns("b"), PackKind::Widgets, files(&[("quote", &format!("{QUOTE}// b\n"))])).unwrap();
    for _ in 0..2 {
        w.probe_pack(&a).unwrap();
        w.probe_pack(&b).unwrap();
    }
    assert_that!(w.1.file_probes.lock().unwrap().len()).is_equal_to(2);
}

#[test]
fn probe_pack_keeps_a_bounded_number_of_probes_per_file() {
    let w = worker(10_000);
    for i in 0..oku_slides_render::FileProbeCache::PER_FILE + 2 {
        let pack = PackWidgets::new("p", ns("p"), PackKind::Widgets, files(&[("quote", &format!("{QUOTE}// {i}\n"))]))
            .unwrap();
        assert_that!(w.probe_pack(&pack).unwrap().files[&wf("quote")].is_valid()).is_true();
    }
    assert_that!(w.1.file_probes.lock().unwrap().len()).is_equal_to(oku_slides_render::FileProbeCache::PER_FILE);
}

#[test]
fn probe_pack_with_a_file_that_loops_gives_a_diagnostic_and_accuses_nothing() {
    // The loop always times out; the budget must also cover the restart and the next file,
    // which a loaded Windows runner did not fit in 300 ms (t-1516).
    let w = worker_without_budget(2_000);
    let pack = PackWidgets::new(
        "boucle",
        ns("boucle"),
        PackKind::Widgets,
        files(&[("boucle", LOOP_ON_IMPORT), ("quote", QUOTE)]),
    )
    .unwrap();
    let probe = w.probe_pack(&pack).unwrap();
    assert_that!(probe.files[&wf("boucle")].is_valid()).is_false();
    assert_that!(unprobed(&probe)).is_equal_to(vec!["quote"]);
    assert_that!(w.is_faulty(&pack)).is_false();
    // Gardé : le seul fichier exécuté de l'appel est `quote`, pas `boucle` de nouveau.
    let probe = w.probe_pack(&pack).unwrap();
    assert_that!(probe.files[&wf("boucle")].is_valid()).is_false();
    assert_that!(probe.unprobed.is_empty()).is_true();
    assert_that!(probe.files[&wf("quote")].is_valid()).is_true();
    assert_that!(w.is_faulty(probe.pack.as_ref().unwrap())).is_false();
}

/// Un fichier `name` qui boucle au chargement.
fn looping_file(name: &str) -> String {
    LOOP_ON_IMPORT.replace("widget(\"boucle\"", &format!("widget(\"{name}\""))
}

#[test]
fn probe_pack_of_looping_files_spends_one_timeout_and_leaves_the_rest_unprobed() {
    // Each call restarts the worker after its loop; 300 ms did not fit that on Windows (t-1516, t-1528).
    let w = worker_without_budget(2_000);
    let (a, b, c) = (looping_file("a"), looping_file("b"), looping_file("c"));
    let pack = PackWidgets::new("boucles", ns("boucles"), PackKind::Widgets, files(&[("a", &a), ("b", &b), ("c", &c)]))
        .unwrap();
    let probe = w.probe_pack(&pack).unwrap();
    assert_that!(probe.files[&wf("c")].diagnostics[0].message.as_str()).starts_with("Not checked yet");
    assert_that!(probe.files.values().all(|p| !p.is_valid())).is_true();
    assert_that!(unprobed(&probe)).is_equal_to(vec!["b", "c"]);
    // Un seul délai dépensé : seule la sonde de `a` est gardée.
    assert_that!(w.1.file_probes.lock().unwrap().len()).is_equal_to(1);
    // Non gardés : sondés aux appels suivants, un par appel.
    assert_that!(unprobed(&w.probe_pack(&pack).unwrap())).is_equal_to(vec!["c"]);
    let probe = w.probe_pack(&pack).unwrap();
    assert_that!(probe.files[&wf("c")].diagnostics[0].message.as_str()).does_not_contain("Not checked yet");
    // Un délai gardé : cassé, plus « non sondé ».
    assert_that!(probe.unprobed.is_empty()).is_true();
}

#[test]
fn probe_pack_with_a_zero_budget_probes_one_file_per_call() {
    let w = worker_without_budget(10_000);
    let pack = PackWidgets::new(
        "casses",
        ns("casses"),
        PackKind::Widgets,
        files(&[("a", "#let a = ("), ("b", "#let b = ("), ("c", "#let c = (")]),
    )
    .unwrap();
    // Le budget épuisé d'emblée n'empêche pas un fichier par appel ; les sondés sont gardés.
    assert_that!(unprobed(&w.probe_pack(&pack).unwrap())).is_equal_to(vec!["b", "c"]);
    assert_that!(unprobed(&w.probe_pack(&pack).unwrap())).is_equal_to(vec!["c"]);
    let probe = w.probe_pack(&pack).unwrap();
    assert_that!(probe.unprobed.is_empty()).is_true();
    assert_that!(probe.files.values().all(|p| !p.is_valid())).is_true();
}

#[test]
fn probe_pack_beyond_max_widgets_does_not_load_the_extra_files() {
    let w = worker_with(10_000, 1);
    let pack = PackWidgets::new("trop", ns("trop"), PackKind::Widgets, files(&[("a", QUOTE), ("b", QUOTE)])).unwrap();
    let probe = w.probe_pack(&pack).unwrap();
    assert_that!(probe.files[&wf("b")].diagnostics[0].message.as_str()).contains("more than 1");
}

#[test]
fn probe_pack_with_a_file_over_max_widget_kib_does_not_load_it() {
    let w = worker(10_000);
    let big = format!("{QUOTE}// {}\n", "x".repeat(256 * 1024));
    let pack = PackWidgets::new("lourd", ns("lourd"), PackKind::Widgets, files(&[("quote", &big)])).unwrap();
    let probe = w.probe_pack(&pack).unwrap();
    assert_that!(probe.files[&wf("quote")].diagnostics[0].message.as_str())
        .is_equal_to("Larger than 256 KiB: not loaded.");
    assert_that!(probe.pack).is_none();
    // Rien n'a été exécuté : aucun travailleur lancé.
    assert_that!(w.link().connected()).is_false();
}

#[test]
fn trial_slot_render_that_loops_times_out_and_accuses_nothing() {
    // Same budget as above: `set_widgets` after the timeout restarts the worker (t-1516).
    let w = worker(2_000);
    let pack = looping_layouts();
    let probe = w.probe_pack(&pack).unwrap();
    let kept = probe.pack.clone().unwrap();
    let base = empty();
    let mut s = w.trial_slot(&Fonts::default(), &Localizer::new(Some("fr")), base).unwrap();
    s.set_widgets(&PackSet::new(vec![kept.clone()]).unwrap(), probe.registry.clone()).unwrap();
    let deck = looping_deck();
    let err = s.render(&deck, &BTreeMap::new(), false).unwrap_err();
    assert_that!(err.kind()).is_equal_to(RenderErrorKind::Timeout);
    assert_that!(w.is_faulty(&kept)).is_false();
    // Pas d'écartement : l'essai suivant retente (délai, pas `PackDisabled`).
    s.set_widgets(&PackSet::new(vec![kept.clone()]).unwrap(), probe.registry).unwrap();
    assert_that!(s.render(&deck, &BTreeMap::new(), false).unwrap_err().kind()).is_equal_to(RenderErrorKind::Timeout);
}

#[test]
fn trial_slot_with_a_faulty_pack_renders_it_until_a_restart_then_is_disabled() {
    let w = worker(3_000);
    let pack = looping_layouts();
    let probe = w.probe_pack(&pack).unwrap();
    let kept = probe.pack.clone().unwrap();
    // Le rendu du deck accuse le pack.
    let mut deck_slot = slot(&w);
    deck_slot.set_widgets(&PackSet::new(vec![kept.clone()]).unwrap(), probe.registry.clone()).unwrap();
    assert_that!(deck_slot.render(&looping_deck(), &BTreeMap::new(), false).unwrap_err().kind())
        .is_equal_to(RenderErrorKind::Timeout);
    assert_that!(w.is_faulty(&kept)).is_true();
    // L'essai pose tout de même le pack fautif, et rend.
    let base = empty();
    let mut s = w.trial_slot(&Fonts::default(), &Localizer::new(Some("fr")), base).unwrap();
    s.set_widgets(&PackSet::new(vec![kept.clone()]).unwrap(), probe.registry).unwrap();
    assert_that!(s.render(&tiny_deck(), &BTreeMap::new(), false)).is_ok();
    // Après une relance, le rejeu l'a écarté : le dire, pas rendre sans lui.
    force_restart(&w, "boucle-c");
    assert_that!(s.render(&tiny_deck(), &BTreeMap::new(), false).unwrap_err().kind())
        .is_equal_to(RenderErrorKind::PackDisabled);
}

#[test]
fn probe_pack_whose_link_cannot_start_leaves_its_files_unprobed() {
    let settings = RenderSettings {
        timeout_ms: 10_000,
        probe_budget_ms: 10_000,
        memory_mib: 4096,
        max_frame_mib: 64,
        max_widget_kib: 256,
        max_widgets: 64,
        max_guide_chars: 4000,
        data_timeout_ms: 120_000,
        data_memory_mib: 4096,
        query_timeout_ms: 30_000,
        query_memory_mib: 4096,
    };
    let w = RenderWorker::new(RenderLaunch::Process { program: "/inexistant/oku-slides".into() }, settings);
    let pack = PackWidgets::new("p", ns("p"), PackKind::Widgets, files(&[("quote", QUOTE)])).unwrap();
    let probe = w.probe_pack(&pack).unwrap();
    // Panne du lien, pas du fichier : non sondé, repris au prochain appel.
    assert_that!(unprobed(&probe)).is_equal_to(vec!["quote"]);
    assert_that!(probe.files[&wf("quote")].is_valid()).is_false();
    assert_that!(w.1.file_probes.lock().unwrap().len()).is_equal_to(0);
}

#[test]
fn probe_pack_limit_diagnostics_speak_the_language_of_the_slots() {
    let w = worker_with(10_000, 2);
    let _fr = slot(&w);
    let big = format!("{QUOTE}// {}\n", "x".repeat(256 * 1024));
    let pack =
        PackWidgets::new("p", ns("p"), PackKind::Widgets, files(&[("a", &big), ("b", QUOTE), ("c", QUOTE)])).unwrap();
    let probe = w.probe_pack(&pack).unwrap();
    assert_that!(probe.files[&wf("a")].diagnostics[0].message.as_str()).is_equal_to("Plus de 256 Kio : non chargé.");
    assert_that!(probe.files[&wf("c")].diagnostics[0].message.as_str())
        .is_equal_to("Le pack a plus de 2 fichiers de widgets : celui-ci n'est pas chargé.");
}

#[test]
fn probe_pack_unprobed_diagnostic_speaks_the_language_of_the_slots() {
    let w = worker_without_budget(10_000);
    let _fr = slot(&w);
    let pack =
        PackWidgets::new("casses", ns("casses"), PackKind::Widgets, files(&[("a", "#let a = ("), ("b", "#let b = (")]))
            .unwrap();
    let probe = w.probe_pack(&pack).unwrap();
    assert_that!(probe.files[&wf("b")].diagnostics[0].message.as_str()).starts_with("Pas encore vérifié");
}

#[test]
fn probe_pack_twice_gives_the_same_registry() {
    let w = worker(10_000);
    let pack = PackWidgets::new("p", ns("p"), PackKind::Widgets, files(&[("quote", QUOTE)])).unwrap();
    let first = w.probe_pack(&pack).unwrap().registry;
    let second = w.probe_pack(&pack).unwrap().registry;
    assert_that!(std::sync::Arc::ptr_eq(&first, &second)).is_true();
}

#[test]
fn probe_pack_of_another_pack_gives_another_registry() {
    let w = worker(10_000);
    let a = PackWidgets::new("p", ns("p"), PackKind::Widgets, files(&[("quote", QUOTE)])).unwrap();
    let b = PackWidgets::new("p", ns("p"), PackKind::Widgets, files(&[("quote", &format!("{QUOTE}// b\n"))])).unwrap();
    let first = w.probe_pack(&a).unwrap().registry;
    assert_that!(std::sync::Arc::ptr_eq(&first, &w.probe_pack(&b).unwrap().registry)).is_false();
}

#[test]
fn sent_assets_are_emptied_on_reconnection_then_sent_again() {
    let w = worker(3_000);
    let mut s = slot(&w);
    let asset = "00ff".to_owned();
    let assets = BTreeMap::from([(asset.clone(), vec![1, 2, 3])]);
    drop(s.render(&tiny_deck(), &assets, false).unwrap());
    force_restart(&w, "boucle-assets");
    w.link().ensure_connected().unwrap();
    // Le travailleur neuf n'a reçu aucun asset.
    assert_that!(w.link().sent_assets.is_empty()).is_true();
    drop(s.render(&tiny_deck(), &assets, false).unwrap());
    assert_that!(w.link().sent_assets.contains(&asset)).is_true();
}

/// A one-page header with these page hashes and looks.
fn header(page_hashes: &[&str], page_looks: &[&str]) -> crate::protocol::CompiledHeader {
    crate::protocol::CompiledHeader {
        generation: 7,
        page_count: 1,
        page_hashes: page_hashes.iter().map(|h| (*h).to_owned()).collect(),
        page_looks: page_looks.iter().map(|h| (*h).to_owned()).collect(),
        layout: oku_slides_render::Layout::default(),
        tokens: None,
        warnings: Vec::new(),
        chart_palette: Vec::new(),
        base_cells: Vec::new(),
        undrawn_charts: Vec::new(),
        lint: None,
    }
}

const ONE: &str = "00000000000000000000000000000001";

#[test]
fn compiled_header_with_valid_hashes_reads_them() {
    let c = RemoteCompiled::from_header(worker(10_000), 1, 0, true, header(&[ONE], &[ONE])).unwrap();
    assert_that!(c.page_look(0)).is_equal_to(Some(1));
    assert_that!(c.page_hash(0)).is_equal_to(Some(1));
}

#[rstest::rstest]
#[case::hash_not_hex(&["pas-un-hash"], &[ONE])]
#[case::look_not_hex(&[ONE], &["pas-un-hash"])]
#[case::look_short(&[ONE], &["1"])]
#[case::look_signed(&[ONE], &["+0000000000000000000000000000001"])]
#[case::look_missing(&[ONE], &[])]
#[case::look_extra(&[ONE], &[ONE, ONE])]
fn compiled_header_with_malformed_hashes_is_a_frame_error_and_releases_its_generation(
    #[case] hashes: &[&str],
    #[case] looks: &[&str],
) {
    let w = worker(10_000);
    let err = RemoteCompiled::from_header(w.clone(), 1, 0, true, header(hashes, looks)).unwrap_err();
    assert_that!(err.kind()).is_equal_to(RenderErrorKind::Frame);
    let deferred = w.1.deferred.lock().unwrap();
    assert_that!(matches!(deferred.as_slice(), [Deferred::Release { slot: 1, generation: 7, epoch: 0 }])).is_true();
}

/// An SVG image of 100 × 100.
const SQUARE_SVG: &[u8] =
    br#"<svg xmlns="http://www.w3.org/2000/svg" width="100" height="100"><rect width="100" height="100"/></svg>"#;

/// The fill of the fallback frame (`luma(230)` in the render crate's `main_source`).
const MISSING_FILL: &str = "#e6e6e6";

/// A slot with the built-in packs and their default theme layer: it draws images.
fn image_slot(w: &RenderWorker) -> RenderSlot {
    let mut s = slot(w);
    let set = oku_slides_render::builtin_pack_set().unwrap();
    s.set_widgets(&set, w.registry_of(&set).unwrap()).unwrap();
    let defaults = oku_slides_render::builtin_component_defaults().unwrap();
    let layer = oku_slides_core::tokens::theme_layer(defaults.iter().map(|(ns, d)| (ns, d.clone())), []);
    s.set_theme(Some(&layer)).unwrap();
    s
}

/// A one-slide deck showing the image `asset`.
fn image_deck(asset: &str) -> oku_slides_core::Deck {
    deck_of(&serde_json::json!({ "id": "s", "kind": oku_slides_core::kinds::essentiel::CONTENT,
        "params": { "title": "T", "blocks": [{ "id": "i", "kind": oku_slides_core::kinds::base::IMAGE,
            "params": { "asset": asset, "fit": "contain" } }] } }))
}

/// `asset` alone, as the bytes of [`SQUARE_SVG`].
fn square(asset: &str) -> BTreeMap<String, Vec<u8>> {
    BTreeMap::from([(asset.to_owned(), SQUARE_SVG.to_vec())])
}

/// t-1295: an asset listed as sent that the worker lacks is sent again, not drawn as a
/// fallback frame. The listing is forged: no hook can kill the worker inside `render`.
#[test]
fn slot_render_of_an_asset_the_worker_lost_sends_it_again() {
    let w = worker(10_000);
    let mut s = image_slot(&w);
    let asset = "sha256:1295";
    w.link().sent_assets.insert(asset.to_owned());
    let svg = s.render(&image_deck(asset), &square(asset), false).unwrap().svg(0).unwrap();
    assert_that!(svg).does_not_contain(MISSING_FILL);
    assert_that!(svg).contains("<image");
}

/// t-1295: a restart forgets each slot's last assets on the host as on the fresh worker,
/// so both evict the same ones and the host never lists an asset the worker dropped.
#[test]
fn restart_forgets_the_last_assets_so_host_and_worker_evict_alike() {
    let w = worker(3_000);
    let (mut first, mut second) = (image_slot(&w), image_slot(&w));
    let (shared, other) = ("sha256:aa", "sha256:bb");
    drop(first.render(&image_deck(shared), &square(shared), false).unwrap());
    force_restart(&w, "boucle-1295");
    drop(second.render(&image_deck(shared), &square(shared), false).unwrap());
    drop(second.render(&image_deck(other), &square(other), false).unwrap());
    // No slot of the fresh worker rendered `shared` last: it evicted it.
    assert_that!(w.link().sent_assets.contains(shared)).is_false();
    let svg = first.render(&image_deck(shared), &square(shared), false).unwrap().svg(0).unwrap();
    assert_that!(svg).does_not_contain(MISSING_FILL);
}
