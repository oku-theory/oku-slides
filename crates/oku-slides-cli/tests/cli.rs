//! The `oku-slides` CLI, run for real.
//!
//! Each test has its own data directory (`OKU_SLIDES_PATHS__DATA`) and picks its
//! locale (`OKU_SLIDES_I18N__LOCALE`).
#![expect(clippy::panic, reason = "test helpers fail through panic!, out of reach of allow-panic-in-tests")]

mod common;

use std::io::Read;
use std::path::Path;
use std::process::{Command, Output, Stdio};
use std::sync::Arc;
use std::time::{Duration, Instant};

use common::{FIXTURE, assert_stdout_lacks, assert_success, builtin_pins, deck_json, oku_slides, workdir};
use oku_slides_core::{
    Deck, Guides, Namespace, PackFiles, PackPin, SourceBundle, SourceLimits, WidgetFile, WidgetRegistry,
};
use oku_slides_platform::RenderLaunch;
use oku_slides_platform::bases::BaseStore;
use oku_slides_platform::config::Settings;
use oku_slides_render_worker::DataWorker;
use oku_slides_session::{PackLibrary, PackManifest, Storage, StoreFiles};
use speculoos::prelude::*;

fn run(cmd: &mut Command) -> Output {
    cmd.output().unwrap_or_else(|e| panic!("oku-slides ne se lance pas : {e}"))
}

fn stdout(out: &Output) -> String {
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn stderr(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

#[test]
fn check_fixture_reports_the_missing_asset_in_each_language() {
    let dir = workdir("check");
    let fr = run(oku_slides(&dir, "fr").args(["check", FIXTURE]));
    assert_that!(fr.status.success()).is_true();
    assert_that!(stderr(&fr)).contains("asset manquant : sha256:0000");
    let en = run(oku_slides(&dir, "en").args(["check", FIXTURE]));
    assert_that!(stderr(&en)).contains("missing asset: sha256:0000");
    assert_that!(stderr(&en)).contains("issue-missing-asset");
}

#[test]
fn check_valid_deck_prints_slide_count() {
    let dir = workdir("valid");
    let deck = dir.join("deck.json");
    std::fs::write(&deck, r#"{"slides":[{"id":"s","kind":"essentiel/title"}]}"#).unwrap();
    let out = run(oku_slides(&dir, "en").args(["check"]).arg(&deck));
    assert_that!(stdout(&out)).is_equal_to("valid deck: 1 slides\n".to_owned());
}

#[test]
fn check_missing_file_fails_with_localized_context() {
    let dir = workdir("missing");
    let out = run(oku_slides(&dir, "fr").args(["check"]).arg(dir.join("absent.json")));
    assert_that!(out.status.success()).is_false();
    assert_that!(stderr(&out)).contains("lecture de");
}

#[test]
fn render_writes_one_svg_per_page_and_the_layout() {
    let dir = workdir("render");
    let out_dir = dir.join("out");
    let out = run(oku_slides(&dir, "en").args(["render", FIXTURE, "--theme", "pro", "--out"]).arg(&out_dir));
    assert_that!(out.status.success()).is_true();
    assert_that!(stdout(&out)).starts_with("8 pages →");
    assert_that!(out_dir.join("page-08.svg").exists()).is_true();
    let layout = std::fs::read_to_string(out_dir.join("layout.json")).unwrap();
    assert_that!(layout).contains("\"slides\"");
}

/// A chart bound to a deck data is drawn: `save` embeds the built-in packs, then `render`
/// draws the saved file through `Renderer::set_deck`, which resolves the view.
#[test]
fn render_command_draws_chart_bound_to_data() {
    let dir = workdir("render-data");
    let slides = serde_json::json!([{ "id": "s", "kind": oku_slides_core::kinds::essentiel::CONTENT, "params": {
        "title": "T", "blocks": [{ "id": "g", "kind": oku_slides_core::kinds::base::CHART,
            "params": { "option": { "data": "d", "xAxis": { "type": "category" }, "series": [{ "type": "bar" }] } } }] } }]);
    let json = serde_json::json!({ "version": oku_slides_core::DECK_VERSION, "slides": slides,
        "data": { "d": { "name": "ventes", "kind": "manual", "table": {
            "generation": "g",
            "columns": [{ "id": "m", "name": "Mois", "type": "text" }, { "id": "v", "name": "Ventes", "type": "number" }],
            "rows": ["r1", "r2"],
            "cells": { "r1/m": "Jan", "r1/v": 3, "r2/m": "Fév", "r2/v": 5 } } } } });
    let deck = dir.join("deck.json");
    std::fs::write(&deck, serde_json::to_vec(&json).unwrap()).unwrap();
    let pdf = dir.join("deck.oku-slides.pdf");
    assert_success("save", &run(oku_slides(&dir, "en").arg("save").arg(&deck).arg(&pdf)), &[]);
    let out_dir = dir.join("out");
    assert_success("render", &run(oku_slides(&dir, "en").arg("render").arg(&pdf).arg("--out").arg(&out_dir)), &[]);
    // A drawn chart is an embedded image; a failure frame is not.
    assert_that!(std::fs::read_to_string(out_dir.join("page-01.svg")).unwrap()).contains("<image");
}

/// `pdf` with its data folded onto a base in a store of `dir`, written to `to`.
fn with_base(dir: &Path, pdf: &Path, to: &Path) {
    let bytes = std::fs::read(pdf).unwrap_or_else(|e| panic!("{e}"));
    let zip = oku_slides_pdf::extract_sources(&bytes)
        .unwrap_or_else(|e| panic!("{e}"))
        .unwrap_or_else(|| panic!("no sources"))
        .zip;
    let storage = Storage::local().unwrap_or_else(|e| panic!("{e}"));
    let store = BaseStore::new(storage, &dir.join("store"), 1 << 30).unwrap_or_else(|e| panic!("{e}"));
    let files = StoreFiles::new(&store);
    let (mut bundle, _) =
        SourceBundle::from_zip_bases(&zip, LIMITS, base_registry(), Some(&files)).unwrap_or_else(|e| panic!("{e}"));
    let (id, data) =
        bundle.deck().data.iter().next().map_or_else(|| panic!("no data"), |(id, d)| (id.clone(), d.clone()));
    // A real Parquet base, written by the data worker as the app's compaction does.
    let settings = Settings::defaults().unwrap_or_else(|e| panic!("{e}")).render;
    let worker = DataWorker::new(RenderLaunch::InProcess, &settings, store.clone());
    let base = worker.compact(&data, 1 << 30).unwrap_or_else(|e| panic!("{e}")).unwrap_or_else(|e| panic!("{e}"));
    assert_that!(
        bundle
            .compact_data(&id, data.table().unwrap_or_else(|| panic!("a manual data")), "e2".to_owned(), base)
            .unwrap_or_else(|e| panic!("{e:?}"))
    )
    .is_true();
    let zip = bundle.to_zip_bases(true, Some(&files)).unwrap_or_else(|e| panic!("{e}"));
    std::fs::write(to, oku_slides_pdf::embed_sources(&bytes, &zip).unwrap_or_else(|e| panic!("{e:?}")))
        .unwrap_or_else(|e| panic!("{e}"));
}

/// The first page of `pdf` rendered by the CLI, after checking the run.
fn first_page(dir: &Path, pdf: &Path, name: &str) -> String {
    let out_dir = dir.join(name);
    let out = run(oku_slides(dir, "fr").arg("render").arg(pdf).arg("--out").arg(&out_dir));
    assert_success("render", &out, &[]);
    let missing =
        oku_slides_i18n::Localizer::new(Some("fr")).tr_with("issue-data-base-missing", &[("data", "ventes".into())]);
    let missing = missing.replace(['\u{2068}', '\u{2069}'], "");
    assert_that!(stderr(&out).replace(['\u{2068}', '\u{2069}'], "")).does_not_contain(missing.as_str());
    std::fs::read_to_string(out_dir.join("page-01.svg")).unwrap_or_else(|e| panic!("page-01.svg : {e}"))
}

/// → the base comes in from the PDF's sources into the CLI's store, and the render process reads
/// it: the chart over the base draws as the same chart over cells, not a failure frame.
#[test]
fn render_of_a_deck_with_a_base_resolves_it() {
    let dir = workdir("render-base");
    let chart = serde_json::json!({ "id": "c", "kind": oku_slides_core::kinds::base::CHART, "params": { "option": {
        "data": "d", "xAxis": { "type": "category" }, "series": [{ "type": "bar" }] } } });
    let slides = serde_json::json!([{ "id": "s", "kind": oku_slides_core::kinds::essentiel::CONTENT,
        "params": { "title": "T", "blocks": [chart] } }]);
    let json = serde_json::json!({ "version": oku_slides_core::DECK_VERSION, "slides": slides,
        "data": { "d": { "name": "ventes", "kind": "manual", "table": {
            "generation": "g", "columns": [{ "id": "m", "name": "Mois", "type": "text" },
                { "id": "v", "name": "Ventes", "type": "number" }],
            "rows": ["r1", "r2"], "cells": { "r1/m": "Jan", "r1/v": 12, "r2/m": "Fév", "r2/v": 30 } } } } });
    let deck = dir.join("deck.json");
    std::fs::write(&deck, serde_json::to_vec(&json).unwrap_or_else(|e| panic!("{e:?}")))
        .unwrap_or_else(|e| panic!("{e:?}"));
    let saved = dir.join("saved.oku-slides.pdf");
    assert_success("save", &run(oku_slides(&dir, "fr").arg("save").arg(&deck).arg(&saved)), &[]);
    let pdf = dir.join("based.oku-slides.pdf");
    with_base(&dir, &saved, &pdf);

    let (over_cells, over_base) = (first_page(&dir, &saved, "cells"), first_page(&dir, &pdf, "based"));

    // A drawn chart is an embedded image; a failure frame is not.
    assert_that!(over_base).contains("<image");
    assert_that!(over_base == over_cells).is_true();
}

#[test]
fn render_with_theme_namespace_uses_that_theme() {
    let dir = workdir("render-theme-namespace");
    let page = |theme: Option<&str>, name: &str| {
        let out_dir = dir.join(name);
        let mut cmd = oku_slides(&dir, "en");
        cmd.args(["render", FIXTURE]);
        if let Some(t) = theme {
            cmd.args(["--theme", t]);
        }
        let out = run(cmd.arg("--out").arg(&out_dir));
        assert_success("render", &out, &[]);
        std::fs::read_to_string(out_dir.join("page-01.svg")).unwrap_or_else(|e| panic!("page-01.svg : {e}"))
    };
    let (default, pro, pro_again) = (page(None, "default"), page(Some("pro"), "pro"), page(Some("pro"), "pro-2"));
    assert_that!(pro == default).is_false();
    assert_that!(pro == pro_again).is_true();
}

/// Le thème du deck enregistré dans `pdf` (son espace de noms), ses épinglages dans `deck.json`, et sa version embarquée ?
fn saved_theme(dir: &Path, pdf: &Path) -> (serde_json::Value, serde_json::Value, bool) {
    let extract = dir.join("extract-theme");
    let opened = run(oku_slides(dir, "en").arg("open").arg(pdf).arg("--out").arg(&extract));
    assert_that!(opened.status.success()).is_true();
    let json = std::fs::read_to_string(extract.join("deck.json")).unwrap_or_else(|e| panic!("deck.json : {e}"));
    let deck: serde_json::Value = serde_json::from_str(&json).unwrap_or_else(|e| panic!("deck.json : {e}"));
    let bundle = sources_of(pdf);
    let pin = bundle.deck().theme.as_ref().and_then(|ns| bundle.deck().themes.get(ns));
    let embedded = pin.is_some_and(|p| bundle.themes.contains_key(&p.version));
    (deck["theme"].clone(), deck["themes"].clone(), embedded)
}

#[test]
fn save_with_theme_name_embeds_that_builtin_theme() {
    let dir = workdir("save-theme");
    let pdf = dir.join("deck.oku-slides.pdf");
    let saved = run(oku_slides(&dir, "en").args(["save", FIXTURE]).arg(&pdf).args(["--theme", "PRO"]));
    assert_that!(saved.status.success()).is_true();
    let (theme, pins, embedded) = saved_theme(&dir, &pdf);
    assert_that!(theme.as_str()).is_equal_to(Some(oku_slides_session::PRO_NAMESPACE));
    assert_that!(pins[oku_slides_session::PRO_NAMESPACE]["id"].as_str())
        .is_equal_to(Some(oku_slides_session::PRO_THEME.to_string().as_str()));
    assert_that!(embedded).is_true();
}

#[test]
fn save_of_a_json_deck_naming_a_theme_without_pins_embeds_that_theme() {
    let dir = workdir("save-json-theme-no-pins");
    let mut deck: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(FIXTURE).unwrap()).unwrap();
    deck["theme"] = serde_json::json!(oku_slides_session::PRO_NAMESPACE);
    let input = dir.join("pro.json");
    std::fs::write(&input, deck.to_string()).unwrap();
    let pdf = dir.join("deck.oku-slides.pdf");
    let saved = run(oku_slides(&dir, "en").arg("save").arg(&input).arg(&pdf));
    assert_that!(saved.status.success()).is_true();
    let (theme, pins, embedded) = saved_theme(&dir, &pdf);
    assert_that!(theme.as_str()).is_equal_to(Some(oku_slides_session::PRO_NAMESPACE));
    assert_that!(pins[oku_slides_session::PRO_NAMESPACE]["id"].as_str())
        .is_equal_to(Some(oku_slides_session::PRO_THEME.to_string().as_str()));
    assert_that!(embedded).is_true();
}

#[test]
fn save_without_theme_embeds_the_default_theme() {
    let dir = workdir("save-default-theme");
    let pdf = dir.join("deck.oku-slides.pdf");
    assert_that!(run(oku_slides(&dir, "en").args(["save", FIXTURE]).arg(&pdf)).status.success()).is_true();
    let (theme, pins, embedded) = saved_theme(&dir, &pdf);
    assert_that!(theme.as_str()).is_equal_to(Some(oku_slides_session::PAPIER_NAMESPACE));
    assert_that!(pins[oku_slides_session::PAPIER_NAMESPACE]["id"].as_str())
        .is_equal_to(Some(oku_slides_session::DEFAULT_THEME.to_string().as_str()));
    assert_that!(embedded).is_true();
}

#[test]
fn save_with_the_name_of_a_library_theme_embeds_its_current_version() {
    let dir = workdir("save-user-theme");
    let id = uuid::Uuid::new_v4();
    let manifest = oku_slides_session::ThemeManifest {
        id,
        name: "Rouge Vif".into(),
        namespace: Namespace::parse("rouge-vif").unwrap_or_else(|| panic!("espace de noms")),
        extends: Vec::new(),
        description: String::new(),
        parent: None,
        created: "2026-10-01T10:00:00Z".into(),
        tokens: serde_json::json!({"color": {"accent": "#ff0000"}}).as_object().cloned().unwrap(),
        guides: Guides::default(),
    };
    let files = manifest.to_files().unwrap();
    let storage = Storage::local().unwrap_or_else(|e| panic!("stockage : {e}"));
    let library = oku_slides_session::ThemeLibrary::new(Some(dir.join("data").join("themes")), storage);
    library.add_version(id, &files).unwrap_or_else(|e| panic!("bibliothèque : {e}"));
    let pdf = dir.join("deck.oku-slides.pdf");
    let saved = run(oku_slides(&dir, "en").args(["save", FIXTURE]).arg(&pdf).args(["--theme", "rouge vif"]));
    assert_that!(saved.status.success()).is_true();
    let (theme, pins, embedded) = saved_theme(&dir, &pdf);
    assert_that!(theme.as_str()).is_equal_to(Some("rouge-vif"));
    assert_that!(pins["rouge-vif"]["id"].as_str()).is_equal_to(Some(id.to_string().as_str()));
    assert_that!(pins["rouge-vif"]["version"].as_str()).is_equal_to(Some(files.version().as_str()));
    assert_that!(embedded).is_true();
}

#[test]
fn render_with_an_unknown_theme_fails_with_a_localized_message() {
    let dir = workdir("render-unknown-theme");
    let out_dir = dir.join("out");
    let out = run(oku_slides(&dir, "fr").args(["render", FIXTURE, "--theme", "inconnu", "--out"]).arg(&out_dir));
    assert_that!(out.status.success()).is_false();
    assert_that!(stderr(&out)).contains("Thème inconnu");
}

#[test]
fn open_out_writes_the_base_pack_beside_the_deck() {
    let dir = workdir("pack-base");
    let pdf = dir.join("deck.oku-slides.pdf");
    assert_that!(run(oku_slides(&dir, "en").args(["save", FIXTURE]).arg(&pdf)).status.success()).is_true();
    let extract = dir.join("extract");
    assert_that!(run(oku_slides(&dir, "en").arg("open").arg(&pdf).arg("--out").arg(&extract)).status.success())
        .is_true();
    let namespaces: Vec<String> = std::fs::read_dir(extract.join("widgets"))
        .unwrap()
        .map(|e| std::fs::read_to_string(e.unwrap().path().join("widgets.json")).unwrap())
        .map(|j| serde_json::from_str::<serde_json::Value>(&j).unwrap()["namespace"].as_str().unwrap().to_owned())
        .collect();
    assert_that!(namespaces).contains("base".to_owned());
}

#[test]
fn save_open_strip_round_trip_keeps_deck_and_assets() {
    let dir = workdir("save");
    let assets = dir.join("assets");
    std::fs::create_dir_all(&assets).unwrap();
    std::fs::write(assets.join("logo.bin"), [1u8, 2, 3]).unwrap();
    let pdf = dir.join("deck.oku-slides.pdf");

    let saved = run(oku_slides(&dir, "en").args(["save", FIXTURE]).arg(&pdf).arg("--assets").arg(&assets));
    assert_that!(saved.status.success()).is_true();
    assert_that!(stdout(&saved)).contains("asset ");
    assert_that!(stdout(&saved)).contains(": 8 pages, PDF");

    let extract = dir.join("extract");
    let opened = run(oku_slides(&dir, "en").arg("open").arg(&pdf).arg("--out").arg(&extract));
    assert_that!(stdout(&opened)).contains(": 8 slides, 1 assets, 0 fonts");
    let deck: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(extract.join("deck.json")).unwrap()).unwrap();
    assert_that!(deck["slides"].as_array().map(Vec::len)).is_equal_to(Some(8));
    assert_that!(std::fs::read_dir(extract.join("assets")).unwrap().count()).is_equal_to(1);

    let bare = dir.join("bare.pdf");
    let stripped = run(oku_slides(&dir, "en").arg("strip").arg(&pdf).arg(&bare));
    assert_that!(stdout(&stripped)).contains("copy without sources");
    let reopened = run(oku_slides(&dir, "en").arg("open").arg(&bare));
    assert_that!(reopened.status.success()).is_false();
    assert_that!(stderr(&reopened)).contains("not created by Oku Slides");
}

#[test]
fn save_with_embed_fonts_puts_the_fonts_in_the_sources() {
    let dir = workdir("fonts");
    let fonts = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/fonts");
    let pdf = dir.join("deck.oku-slides.pdf");
    let saved = run(oku_slides(&dir, "en").args(["--fonts", fonts, "save", FIXTURE]).arg(&pdf).arg("--embed-fonts"));
    assert_success("save --embed-fonts", &saved, &[]);
    let opened = run(oku_slides(&dir, "en").arg("open").arg(&pdf));
    // Sans ce contrôle, un `open` en échec (stdout vide) passerait le test.
    assert_success("open", &opened, &[("save --embed-fonts", &saved)]);
    // En cas d'échec : stdout et stderr des deux commandes (t-635, échec vu une fois sans cause connue).
    assert_stdout_lacks("open", &opened, " 0 fonts", &[("save --embed-fonts", &saved)]);
}

#[test]
fn schema_prints_json_even_into_a_closed_pipe() {
    let dir = workdir("schema");
    let out = run(oku_slides(&dir, "en").arg("schema"));
    let schema: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_that!(schema.to_string()).contains("set_param");

    // Le lecteur ferme le tube tout de suite : pas de panique, pas d'erreur.
    let mut child = oku_slides(&dir, "en").arg("schema").stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    drop(child.stdout.take());
    let status = child.wait().unwrap();
    let mut err = String::new();
    child.stderr.take().unwrap().read_to_string(&mut err).unwrap();
    assert_that!(err).does_not_contain("panicked");
    assert_that!(status.success()).is_true();
}

#[test]
fn bench_measures_every_step_and_round_trips() {
    let dir = workdir("bench");
    let out = run(oku_slides(&dir, "fr").args(["bench", FIXTURE, "--iterations", "1"]));
    assert_that!(out.status.success()).is_true();
    assert_that!(stdout(&out)).contains("aller-retour du deck              identique");
}

#[test]
fn bench_zero_iterations_is_refused() {
    let dir = workdir("bench0");
    let out = run(oku_slides(&dir, "en").args(["bench", FIXTURE, "--iterations", "0"]));
    assert_that!(out.status.success()).is_false();
    assert_that!(stderr(&out)).contains("--iterations must be > 0");
}

#[test]
fn help_is_in_the_configured_language() {
    let dir = workdir("help");
    assert_that!(stdout(&run(oku_slides(&dir, "fr").arg("--help")))).contains("Rendu et stockage des decks Oku Slides");
    let save = stdout(&run(oku_slides(&dir, "en").args(["save", "--help"])));
    assert_that!(save).contains("Also embed the --fonts fonts in the sources");
}

#[test]
fn invalid_setting_stops_with_a_clear_error() {
    let dir = workdir("settings");
    let out = run(oku_slides(&dir, "en").env("OKU_SLIDES_SERVE__PORT", "not-a-port").arg("schema"));
    assert_that!(out.status.success()).is_false();
    assert_that!(stderr(&out)).contains("serve.port");
}

const LIMITS: SourceLimits = SourceLimits { replica_bytes: 1 << 24, total_bytes: 1 << 26, compact_after_secs: 0 };

/// Le pack `quote` du plan 1.
const QUOTE: &str = r#"#import "/oku-slides/lib.typ": widget, field, params as p
#let widget = widget("quote", params: (body: p.rich(), source: p.plain()),
  (args, ctx) => field(ctx, "body", emph(args.body)))
"#;

/// Un widget `boucle` qui boucle au rendu, hors des gardes de Typst.
const LOOP_ON_RENDER: &str = r#"#import "/oku-slides/lib.typ": widget, params as p
#let widget = widget("boucle", params: (body: p.plain()),
  (args, ctx) => { let n = 0; for _ in range(100000) { for _ in range(100000) { n += 1 } }; [#n] })
"#;

fn base_registry() -> Arc<WidgetRegistry> {
    let probe = serde_json::from_str(include_str!("../../../fixtures/widgets/builtin-registry.json"))
        .unwrap_or_else(|e| panic!("registre de base : {e}"));
    Arc::new(WidgetRegistry::from_probe(probe).unwrap_or_else(|e| panic!("registre de base : {e}")))
}

/// Une première version du pack `id`, avec ses fichiers de widgets `(nom, source)`.
fn pack_files(id: uuid::Uuid, widgets: &[(&str, &str)]) -> PackFiles {
    let manifest = PackManifest {
        id,
        name: "Pack".to_owned(),
        namespace: oku_slides_core::Namespace::parse("pack").unwrap_or_else(|| panic!("espace de noms")),
        requires: vec![],
        description: String::new(),
        parent: None,
        created: "2026-10-01T00:00:00Z".to_owned(),
        scope: oku_slides_core::PackScope::Library,
        profiles: Vec::new(),
        examples: std::collections::BTreeMap::default(),
        styles: std::collections::BTreeMap::default(),
        tokens: Vec::new(),
        order: Vec::new(),
        guides: Guides::default(),
        data: std::collections::BTreeMap::new(),
    };
    let widgets = widgets
        .iter()
        .map(|(name, source)| {
            let file = WidgetFile::parse(name).unwrap_or_else(|| panic!("nom de widget invalide : {name}"));
            (file, (*source).to_owned())
        })
        .collect();
    manifest.to_files(oku_slides_core::PackKind::Widgets, widgets).unwrap_or_else(|e| panic!("pack.json : {e}"))
}

/// Ajoute un pack de l'utilisateur à la bibliothèque de `dir` ; sa référence.
fn user_pack(dir: &Path, widgets: &[(&str, &str)]) -> PackPin {
    let id = uuid::Uuid::new_v4();
    let files = pack_files(id, widgets);
    let storage = Storage::local().unwrap_or_else(|e| panic!("stockage : {e}"));
    let themes = oku_slides_session::ThemeLibrary::new(Some(dir.join("data").join("themes")), storage.clone());
    let library = PackLibrary::new(
        Some(dir.join("data").join("widgets")),
        Some(dir.join("data").join("layouts")),
        themes,
        storage,
    );
    library.add_version(id, &files).unwrap_or_else(|e| panic!("bibliothèque : {e}"));
    PackPin { id, version: files.version(), requires: vec![] }
}

fn sources_of(pdf: &Path) -> SourceBundle {
    let bytes = std::fs::read(pdf).unwrap_or_else(|e| panic!("lecture du PDF : {e}"));
    let found = oku_slides_pdf::extract_sources(&bytes)
        .unwrap_or_else(|e| panic!("sources du PDF : {e}"))
        .unwrap_or_else(|| panic!("PDF sans sources"));
    SourceBundle::from_zip(&found.zip, LIMITS, base_registry()).unwrap_or_else(|e| panic!("sources : {e}")).0
}

#[test]
fn save_of_a_deck_embeds_the_default_widget_and_layout_packs() {
    let dir = workdir("pack-default");
    let pdf = dir.join("deck.oku-slides.pdf");
    assert_that!(run(oku_slides(&dir, "en").args(["save", FIXTURE]).arg(&pdf)).status.success()).is_true();
    let bundle = sources_of(&pdf);
    let base = bundle.deck().widgets.get(&oku_slides_core::kinds::base::namespace()).cloned().unwrap();
    assert_that!(base.id).is_equal_to(oku_slides_session::BASE_PACK);
    assert_that!(bundle.packs.contains_key(&base.version)).is_true();
    let essentiel = bundle.deck().layouts.get(&oku_slides_core::kinds::essentiel::namespace()).cloned().unwrap();
    assert_that!(essentiel.id).is_equal_to(oku_slides_session::ESSENTIEL_PACK);
    assert_that!(bundle.packs.contains_key(&essentiel.version)).is_true();
}

#[test]
fn save_embeds_the_referenced_pack_and_renders_its_widgets() {
    let dir = workdir("pack-quote");
    let r = user_pack(&dir, &[("quote", QUOTE)]);
    let deck = dir.join("deck.json");
    std::fs::write(
        &deck,
        serde_json::to_vec(&deck_json(serde_json::json!({ "pack": r }), serde_json::json!([{ "id": "s", "kind": oku_slides_core::kinds::essentiel::CONTENT, "params": { "title": "T", "blocks": [
            { "id": "q", "kind": "pack/quote", "params": { "body": [{ "runs": [{ "t": "Tout coule." }] }], "source": "H" } }
        ] } }])))
        .unwrap(),
    )
    .unwrap();
    let pdf = dir.join("deck.oku-slides.pdf");
    let saved = run(oku_slides(&dir, "en").arg("save").arg(&deck).arg(&pdf));
    assert_that!(saved.status.success()).is_true();
    assert_that!(stdout(&saved)).contains(": 1 pages, PDF");
    assert_that!(sources_of(&pdf).packs.contains_key(&r.version)).is_true();
    let out = dir.join("out");
    assert_that!(run(oku_slides(&dir, "en").arg("render").arg(&pdf).arg("--out").arg(&out)).status.success()).is_true();
}

/// Un PDF reçu dont le pack boucle : la CLI s'arrête au délai, sans geler.
#[test]
fn render_of_a_pdf_whose_pack_loops_stops_at_the_timeout() {
    let dir = workdir("pack-loop");
    let base = dir.join("base.oku-slides.pdf");
    assert_that!(run(oku_slides(&dir, "en").args(["save", FIXTURE]).arg(&base)).status.success()).is_true();
    let pdf = oku_slides_pdf::strip_sources(&std::fs::read(&base).unwrap()).unwrap();
    let id = uuid::Uuid::new_v4();
    let files = pack_files(id, &[("boucle", LOOP_ON_RENDER)]);
    let deck: Deck = serde_json::from_value(deck_json(
        serde_json::json!({ "pack": { "id": id, "version": files.version() } }),
        serde_json::json!([{ "id": "s", "kind": oku_slides_core::kinds::essentiel::CONTENT, "params": { "blocks": [
            { "id": "l", "kind": "pack/boucle", "params": { "body": "x" } }] } }]),
    ))
    .unwrap();
    let mut bundle = SourceBundle::new(deck, base_registry()).unwrap();
    bundle.add_pack(files);
    for files in builtin_pins().2 {
        bundle.add_pack(files);
    }
    let looping = dir.join("boucle.oku-slides.pdf");
    std::fs::write(&looping, oku_slides_pdf::embed_sources(&pdf, &bundle.to_zip().unwrap()).unwrap()).unwrap();

    let started = Instant::now();
    let mut child = oku_slides(&dir, "en")
        .env("OKU_SLIDES_RENDER__TIMEOUT_MS", "1000")
        .arg("render")
        .arg(&looping)
        .arg("--out")
        .arg(dir.join("out"))
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let status = loop {
        if let Some(status) = child.try_wait().unwrap() {
            break status;
        }
        if started.elapsed() > Duration::from_secs(30) {
            let _ = child.kill();
            panic!("la CLI est gelée par le pack qui boucle");
        }
        std::thread::sleep(Duration::from_millis(50));
    };
    assert_that!(status.success()).is_false();
    let mut err = String::new();
    child.stderr.take().unwrap().read_to_string(&mut err).unwrap();
    assert_that!(err).contains("1000 ms");
}

/// t-2014: a JSON deck whose pack is in the library loads it at render: the pack's widget is drawn.
#[test]
fn render_of_a_json_deck_loads_its_pack_from_the_library() {
    let dir = workdir("pack-json");
    let r = user_pack(&dir, &[("quote", QUOTE)]);
    let deck = dir.join("deck.json");
    let json = deck_json(
        serde_json::json!({ "pack": r }),
        serde_json::json!([{ "id": "s", "kind": oku_slides_core::kinds::essentiel::CONTENT, "params": { "title": "T", "blocks": [
            { "id": "q", "kind": "pack/quote", "params": { "body": [{ "runs": [{ "t": "Tout coule." }] }], "source": "H" } }
        ] } }]),
    );
    std::fs::write(&deck, serde_json::to_vec(&json).unwrap()).unwrap();
    let out_dir = dir.join("out");
    let rendered = run(oku_slides(&dir, "en").arg("render").arg(&deck).arg("--out").arg(&out_dir));
    assert_success("render", &rendered, &[]);
    assert_that!(stderr(&rendered).contains("missing")).is_false();
    // The widget has a field box only when its pack is loaded: an unknown widget lays out none.
    let layout: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(out_dir.join("layout.json")).unwrap()).unwrap();
    let drawn = layout["fields"].as_array().unwrap().iter().any(|f| f["owner"] == "q" && f["field"] == "body");
    assert_that!(drawn).is_true();
}

/// t-2014: a JSON deck whose pack is not in the library fails `render` (non-zero exit) with a localized error (French here), and `check` reports it as an issue;
/// nothing falls back to the base pack and no page is written.
#[test]
fn a_json_deck_whose_pack_is_not_in_the_library_fails_with_a_localized_error() {
    let dir = workdir("pack-json-missing");
    let id = uuid::Uuid::new_v4();
    let r = PackPin { id, version: pack_files(id, &[("quote", QUOTE)]).version(), requires: vec![] };
    let deck = dir.join("deck.json");
    let json = deck_json(
        serde_json::json!({ "pack": r }),
        serde_json::json!([{ "id": "s", "kind": oku_slides_core::kinds::essentiel::TITLE }]),
    );
    std::fs::write(&deck, serde_json::to_vec(&json).unwrap()).unwrap();
    let out_dir = dir.join("out");
    let rendered = run(oku_slides(&dir, "fr").arg("render").arg(&deck).arg("--out").arg(&out_dir));
    assert_that!(rendered.status.success()).is_false();
    assert_that!(stderr(&rendered)).contains("est introuvable");
    assert_that!(out_dir.join("page-01.svg").exists()).is_false();
    // `check` reports the same pack as an issue, as it does every issue (it exits 0), and does not call the deck valid.
    let checked = run(oku_slides(&dir, "fr").arg("check").arg(&deck));
    assert_that!(stderr(&checked)).contains("est introuvable");
    assert_that!(stdout(&checked)).is_equal_to(String::new());
}

/// Un PDF reçu dont le pack `quote` n'est pas dans la bibliothèque de `dir`.
fn received_quote_pdf(dir: &Path) -> (std::path::PathBuf, PackPin) {
    let base = dir.join("base.oku-slides.pdf");
    assert_that!(run(oku_slides(dir, "en").args(["save", FIXTURE]).arg(&base)).status.success()).is_true();
    let pdf = oku_slides_pdf::strip_sources(&std::fs::read(&base).unwrap_or_else(|e| panic!("{e}")))
        .unwrap_or_else(|e| panic!("{e}"));
    let id = uuid::Uuid::new_v4();
    let files = pack_files(id, &[("quote", QUOTE)]);
    let r = PackPin { id, version: files.version(), requires: vec![] };
    let deck: Deck = serde_json::from_value(deck_json(serde_json::json!({ "pack": r }), serde_json::json!([{ "id": "s", "kind": oku_slides_core::kinds::essentiel::CONTENT, "params": { "title": "T", "blocks": [
            { "id": "q", "kind": "pack/quote", "params": { "body": [{ "runs": [{ "t": "Tout coule." }] }], "source": "H" } }
        ] } }])))
    .unwrap_or_else(|e| panic!("{e}"));
    let mut bundle = SourceBundle::new(deck, base_registry()).unwrap_or_else(|e| panic!("{e}"));
    bundle.add_pack(files);
    for files in builtin_pins().2 {
        bundle.add_pack(files);
    }
    let received = dir.join("recu.oku-slides.pdf");
    std::fs::write(
        &received,
        oku_slides_pdf::embed_sources(&pdf, &bundle.to_zip().unwrap_or_else(|e| panic!("{e}")))
            .unwrap_or_else(|e| panic!("{e}")),
    )
    .unwrap_or_else(|e| panic!("{e}"));
    (received, r)
}

/// t-328 : `open --out` extrait le pack, que `save` réembarque sans la bibliothèque.
#[test]
fn open_out_then_save_keeps_a_received_pack_missing_from_the_library() {
    let dir = workdir("pack-recu");
    let (received, r) = received_quote_pdf(&dir);
    let extract = dir.join("extract");
    let opened = run(oku_slides(&dir, "en").arg("open").arg(&received).arg("--out").arg(&extract));
    assert_that!(opened.status.success()).is_true();
    let pack_dir = extract.join("widgets").join(r.version.hex());
    assert_that!(pack_dir.join("widgets.json").exists()).is_true();
    assert_that!(pack_dir.join("widgets").join("quote.typ").exists()).is_true();

    let pdf = dir.join("again.oku-slides.pdf");
    let saved = run(oku_slides(&dir, "en").arg("save").arg(extract.join("deck.json")).arg(&pdf));
    assert_that!(saved.status.success()).is_true();
    let bundle = sources_of(&pdf);
    assert_that!(bundle.deck().widgets.get(&Namespace::parse("pack").unwrap())).is_equal_to(Some(&r));
    assert_that!(bundle.packs.contains_key(&r.version)).is_true();
}

/// t-328 : une version introuvable partout (ou altérée à côté du deck) arrête `save`.
#[test]
fn save_of_a_deck_whose_pack_is_found_nowhere_fails_with_a_localized_error() {
    let dir = workdir("pack-introuvable");
    let (received, r) = received_quote_pdf(&dir);
    let extract = dir.join("extract");
    assert_that!(run(oku_slides(&dir, "en").arg("open").arg(&received).arg("--out").arg(&extract)).status.success())
        .is_true();
    // Le pack à côté du deck est altéré : sa version ne correspond plus.
    let widgets = extract.join("widgets").join(r.version.hex()).join("widgets").join("quote.typ");
    std::fs::write(&widgets, format!("{QUOTE}\n// altéré\n")).unwrap();
    let pdf = dir.join("again.oku-slides.pdf");
    let saved = run(oku_slides(&dir, "fr").arg("save").arg(extract.join("deck.json")).arg(&pdf));
    assert_that!(saved.status.success()).is_false();
    assert_that!(stderr(&saved)).contains("est introuvable");
    assert_that!(pdf.exists()).is_false();
}

/// t-1879: a PDF whose sources the app v12 saved (`fixtures/compat/v12.3.0-app.zip`: default packs
/// pinned, chart and table data inline) renders its chart, and the CLI lifts the data into deck
/// data at load as the app does at open: `open --out` writes the lifted deck.
#[test]
fn render_v12_pdf_renders_chart_data() {
    let dir = workdir("v12-app");
    let base = dir.join("base.oku-slides.pdf");
    assert_success("save", &run(oku_slides(&dir, "en").args(["save", FIXTURE]).arg(&base)), &[]);
    let pdf = oku_slides_pdf::strip_sources(&std::fs::read(&base).unwrap()).unwrap();
    let zip = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../fixtures/compat/v12.3.0-app.zip")).unwrap();
    let v12 = dir.join("v12.oku-slides.pdf");
    std::fs::write(&v12, oku_slides_pdf::embed_sources(&pdf, &zip).unwrap()).unwrap();

    let out_dir = dir.join("out");
    let out = run(oku_slides(&dir, "en").arg("render").arg(&v12).arg("--out").arg(&out_dir));
    assert_success("render", &out, &[]);
    let dropped = oku_slides_i18n::Localizer::new(Some("en"))
        .tr_with("issue-data-inline-dropped", &[("element", "g1".into())])
        .replace(['\u{2068}', '\u{2069}'], "");
    let (_, dropped) = dropped.split_once(':').unwrap_or_else(|| panic!("no colon in {dropped}"));
    assert_that!(stderr(&out).replace(['\u{2068}', '\u{2069}'], "")).does_not_contain(dropped.trim());
    // The slide is laid out (an unknown slide kind lays out no box) and the chart is drawn.
    assert_that!(std::fs::read_to_string(out_dir.join("layout.json")).unwrap()).contains("\"g1\"");
    assert_that!(std::fs::read_to_string(out_dir.join("page-01.svg")).unwrap()).contains("<image");

    let open_dir = dir.join("open");
    assert_success("open", &run(oku_slides(&dir, "en").arg("open").arg(&v12).arg("--out").arg(&open_dir)), &[]);
    let deck: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(open_dir.join("deck.json")).unwrap()).unwrap();
    let blocks = &deck["slides"][0]["params"]["blocks"];
    let chart = blocks[0]["params"]["option"]["data"].as_str().unwrap_or_else(|| panic!("g1 not bound: {blocks}"));
    let table = blocks[1]["params"]["data"]["data"].as_str().unwrap_or_else(|| panic!("tb1 not bound: {blocks}"));
    assert_that!(deck["data"][chart]["table"]["rows"].as_array().map(Vec::len)).is_equal_to(Some(4));
    assert_that!(deck["data"][table]["table"]["rows"].as_array().map(Vec::len)).is_equal_to(Some(3));
    assert_that!(deck.to_string()).does_not_contain("\"dataset\"");
}
