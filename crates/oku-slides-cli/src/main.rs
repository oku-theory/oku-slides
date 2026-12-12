//! `oku-slides` : outil en ligne de commande pour rendre, enregistrer, rouvrir
//! et importer des decks Oku Slides sans l'app. Sert aussi aux tests et aux mesures.
//!
//! Les résultats vont sur stdout ([`out`]), les journaux sur stderr ; l'aide
//! et les messages sont dans la langue des réglages.

mod bench;
mod guard;
mod host;
mod import;
mod knowledge_cmd;
mod library;
mod out;
mod pack_render;
mod replay;
mod serve;
mod sse;
mod usage_cmd;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;

use clap::{CommandFactory, FromArgMatches, Parser, Subcommand};
use color_eyre::eyre::{Result, WrapErr, eyre};

use oku_slides_core::{
    ChartLabels, Deck, Issue, PackFiles, PackVersion, SourceBundle, SourceLimits, WidgetRegistry, normalize, validate,
};
use oku_slides_i18n::{Localize, Localizer};
use oku_slides_platform::Platform;
use oku_slides_render::{Fonts, PackSet};
use oku_slides_session::{
    DeckResults, Lifted, PackLibrary, ProbedWidgets, Storage, StoreFiles, ThemeLibrary, adopt_default_theme,
    embed_theme, inline_lists, lift_stored, read_document, repair_theme_closure, sources_theme_layer,
    sources_with_packs,
};

use crate::bench::ms;
use crate::import::{ImportArgs, ImportMode, ReferenceMode};
use crate::knowledge_cmd::{export_knowledge, knowledge_warnings};
use crate::library::deck_pack_versions;
use crate::out::Out;
use crate::usage_cmd::{CliBy, UsageArgs};

// L'aide de chaque commande et option vient des messages Fluent
// (`cli-cmd-…`, `cli-arg-…`) : voir `command`.
#[derive(Parser)]
#[command(name = "oku-slides", version)]
struct Cli {
    #[arg(long, global = true)]
    fonts: Option<PathBuf>,
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    Check {
        deck: PathBuf,
    },
    Render {
        input: PathBuf,
        #[arg(long, default_value = "out")]
        out: PathBuf,
        #[arg(long)]
        theme: Option<String>,
    },
    Save {
        deck: PathBuf,
        output: PathBuf,
        #[arg(long)]
        assets: Option<PathBuf>,
        #[arg(long)]
        embed_fonts: bool,
        #[arg(long)]
        theme: Option<String>,
    },
    Open {
        input: PathBuf,
        #[arg(long)]
        out: Option<PathBuf>,
    },
    Strip {
        input: PathBuf,
        output: PathBuf,
    },
    Import {
        input: PathBuf,
        #[arg(long, value_enum, default_value_t = ImportMode::Retrofit)]
        mode: ImportMode,
        #[arg(long)]
        pack: Vec<String>,
        #[arg(long)]
        theme: Option<String>,
        #[arg(short = 'o', long)]
        output: PathBuf,
        #[arg(long)]
        report: Option<PathBuf>,
        #[arg(long)]
        no_system_fonts: bool,
        #[arg(long, value_enum)]
        reference: Option<ReferenceMode>,
    },
    Bench {
        deck: PathBuf,
        #[arg(long, default_value_t = 5)]
        iterations: usize,
    },
    Schema,
    Usage {
        #[arg(required = true)]
        decks: Vec<PathBuf>,
        #[arg(long, value_enum, default_value_t = CliBy::Day)]
        by: CliBy,
        #[arg(long)]
        since: Option<String>,
        #[arg(long)]
        until: Option<String>,
        #[arg(long)]
        json: bool,
    },
    Serve {
        input: Option<PathBuf>,
        #[arg(long)]
        port: Option<u16>,
        #[arg(long, default_value = "ui/dist")]
        ui: PathBuf,
    },
    Replay {
        #[command(subcommand)]
        cmd: replay::ReplayCmd,
    },
}

/// La ligne de commande, avec l'aide dans la langue de l'utilisateur.
fn command(l: &Localizer) -> clap::Command {
    let help = |id: &str| l.tr(id);
    Cli::command()
        .about(help("cli-about"))
        .mut_arg("fonts", |a| a.help(help("cli-arg-fonts")))
        .mut_subcommand("check", |c| c.about(help("cli-cmd-check")).mut_arg("deck", |a| a.help(help("cli-arg-deck"))))
        .mut_subcommand("render", |c| {
            c.about(help("cli-cmd-render"))
                .mut_arg("input", |a| a.help(help("cli-arg-input")))
                .mut_arg("out", |a| a.help(help("cli-arg-out")))
                .mut_arg("theme", |a| a.help(help("cli-arg-theme")))
        })
        .mut_subcommand("save", |c| {
            c.about(help("cli-cmd-save"))
                .mut_arg("deck", |a| a.help(help("cli-arg-deck")))
                .mut_arg("output", |a| a.help(help("cli-arg-output")))
                .mut_arg("assets", |a| a.help(help("cli-arg-assets")))
                .mut_arg("embed_fonts", |a| a.help(help("cli-arg-embed-fonts")))
                .mut_arg("theme", |a| a.help(help("cli-arg-theme")))
        })
        .mut_subcommand("open", |c| {
            c.about(help("cli-cmd-open"))
                .mut_arg("input", |a| a.help(help("cli-arg-input")))
                .mut_arg("out", |a| a.help(help("cli-arg-extract")))
        })
        .mut_subcommand("strip", |c| {
            c.about(help("cli-cmd-strip"))
                .mut_arg("input", |a| a.help(help("cli-arg-input")))
                .mut_arg("output", |a| a.help(help("cli-arg-output")))
        })
        .mut_subcommand("import", |c| {
            c.about(help("cli-cmd-import"))
                .mut_arg("input", |a| a.help(help("cli-arg-pptx")))
                .mut_arg("mode", |a| a.help(help("cli-arg-mode")))
                .mut_arg("pack", |a| a.help(help("cli-arg-pack")))
                .mut_arg("theme", |a| a.help(help("cli-arg-import-theme")))
                .mut_arg("output", |a| a.help(help("cli-arg-output")))
                .mut_arg("report", |a| a.help(help("cli-arg-report")))
                .mut_arg("no_system_fonts", |a| a.help(help("cli-arg-no-system-fonts")))
                .mut_arg("reference", |a| a.help(help("cli-arg-reference")))
        })
        .mut_subcommand("bench", |c| {
            c.about(help("cli-cmd-bench"))
                .mut_arg("deck", |a| a.help(help("cli-arg-deck")))
                .mut_arg("iterations", |a| a.help(help("cli-arg-iterations")))
        })
        .mut_subcommand("schema", |c| c.about(help("cli-cmd-schema")))
        .mut_subcommand("usage", |c| {
            c.about(help("cli-cmd-usage"))
                .mut_arg("decks", |a| a.help(help("cli-arg-usage-decks")))
                .mut_arg("by", |a| a.help(help("cli-arg-usage-by")))
                .mut_arg("since", |a| a.help(help("cli-arg-usage-since")))
                .mut_arg("until", |a| a.help(help("cli-arg-usage-until")))
                .mut_arg("json", |a| a.help(help("cli-arg-usage-json")))
        })
        .mut_subcommand("serve", |c| {
            c.about(help("cli-cmd-serve"))
                .mut_arg("input", |a| a.help(help("cli-arg-serve-input")))
                .mut_arg("port", |a| a.help(help("cli-arg-port")))
                .mut_arg("ui", |a| a.help(help("cli-arg-ui")))
        })
        .mut_subcommand("replay", |c| replay::help(c, l))
}

fn read_deck(storage: &Storage, l: &Localizer, path: &Path) -> Result<Deck> {
    parse_deck(l, path, &read_bytes(storage, l, path)?)
}

fn read_bytes(storage: &Storage, l: &Localizer, path: &Path) -> Result<Vec<u8>> {
    storage.read(path).wrap_err_with(|| l.tr_with("cli-reading", &[("path", path.display().to_string().into())]))
}

fn parse_deck(l: &Localizer, path: &Path, bytes: &[u8]) -> Result<Deck> {
    serde_json::from_slice(bytes)
        .wrap_err_with(|| l.tr_with("cli-invalid-deck", &[("path", path.display().to_string().into())]))
}

/// Le deck de `bundle` adopte Papier s'il n'a pas de thème, puis refait la fermeture de son thème si elle manque.
///
/// Comme à l'ouverture d'une session : un JSON qui nomme un thème sans épinglages se rend avec ce thème.
fn adopt_theme(themes: &ThemeLibrary, bundle: &mut SourceBundle, l: &Localizer) -> Result<()> {
    adopt_default_theme(themes, bundle).map_err(|e| eyre!(e.localize(l)))?;
    repair_theme_closure(themes, bundle).map_err(|e| eyre!(e.localize(l)))?;
    Ok(())
}

/// Le deck de `bundle` prend le thème `wanted` (espace de noms, id ou nom) et sa fermeture, embarquée.
fn use_theme(themes: &ThemeLibrary, bundle: &mut SourceBundle, wanted: &str, l: &Localizer) -> Result<()> {
    let (ns, pins) = embed_theme(themes, wanted, bundle).map_err(|e| eyre!(e.localize(l)))?;
    let mut deck = bundle.deck().clone();
    deck.theme = Some(ns);
    deck.themes = pins;
    bundle.apply_silent(deck)?;
    Ok(())
}

/// Loads a deck from a JSON or a .oku-slides.pdf; `limits` bounds the sources read from the PDF.
/// Also returns the widgets of the pack it embeds: the deck is read again and validated with
/// them, not with the base `base` alone.
/// The boolean is true when no issue was logged.
fn load_bundle(
    platform: &Platform,
    l: &Localizer,
    path: &Path,
    limits: SourceLimits,
    base: &Arc<WidgetRegistry>,
) -> Result<(SourceBundle, ProbedWidgets, bool)> {
    // The deck's data bases go into the store of the CLI's data folder, like the app's.
    let store = platform.bases().wrap_err_with(|| l.tr("session-bases-unavailable"))?;
    let read = |registry| {
        read_document(&platform.storage, path, limits, registry, Some(&StoreFiles::new(&store)))
            .wrap_err_with(|| l.tr_with("cli-reading", &[("path", path.display().to_string().into())]))
    };
    let mut opened = read(base)?;
    let widgets = ProbedWidgets::probe(platform, Some(&store), base, opened.sources.deck(), &opened.sources.packs)
        .map_err(|e| eyre!(e.localize(l)))?;
    if !Arc::ptr_eq(&widgets.registry, base) {
        // Relu avec les widgets du pack : sa validation ne les dit plus inconnus.
        opened = read(&widgets.registry)?;
    }
    // Before anything applies the read deck, as the app's open does: inline data lifted, an
    // older replica upgraded in memory (the file changes only on `save`).
    let lifted = lift_stored(&mut opened.sources, &ChartLabels::new(l)).map_err(|e| eyre!(e.localize(l)))?;
    // Held for the run: another process's collection leaves the bases this one reads.
    store.lease(&opened.sources.bases)?;
    if opened.modified_elsewhere {
        tracing::warn!(path = %path.display(), "{}", l.tr("cli-pdf-modified"));
    }
    // Un deck JSON ne vérifie pas ses épinglages : une version absente se signale ici, sans doublon.
    let mut issues = opened.issues.clone();
    issues.extend(lifted.dropped);
    issues.extend(lifted.warnings);
    for pin in opened.sources.deck().widgets.values() {
        let issue = Issue::pack_version_missing(&pin.version);
        if !opened.sources.packs.contains_key(&pin.version) && !issues.contains(&issue) {
            issues.push(issue);
        }
    }
    let clean = log_issues(l, &issues);
    Ok((opened.sources, widgets, clean))
}

/// Signale les problèmes du deck ; vrai s'il n'y en a pas.
fn report_issues(l: &Localizer, deck: &Deck, registry: &WidgetRegistry, assets: &BTreeMap<String, Vec<u8>>) -> bool {
    let ids = assets.keys().cloned().collect();
    log_issues(l, &validate(deck, registry, Some(&ids)))
}

/// Journalise `issues` ; vrai s'il n'y en a pas.
pub(crate) fn log_issues(l: &Localizer, issues: &[Issue]) -> bool {
    for issue in issues {
        let (code, text) = (issue.message.id(), issue.localize(l));
        tracing::warn!("{}", l.tr_with("cli-deck-issue", &[("code", code.into()), ("issue", text.into())]));
    }
    issues.is_empty()
}

/// Les versions des packs que `deck` épingle, par empreinte ; vide sans pack.
///
/// Elles viennent de [`deck_pack_versions`] : à côté du deck, puis de la
/// bibliothèque, vérifiées ; l'une introuvable : erreur. `deck_dir` : le dossier du
/// deck et la borne de la copie qui s'y trouve (`[sources] max_sources_mib`).
fn deck_pack(
    storage: &Storage,
    library: &PackLibrary,
    l: &Localizer,
    deck_dir: (&Path, usize),
    deck: &Deck,
) -> Result<BTreeMap<PackVersion, PackFiles>> {
    deck_pack_versions(storage, library, deck_dir, deck).map_err(|(_, pin)| {
        let args = [("id", pin.id.to_string().into()), ("version", pin.version.as_str().into())];
        eyre!(l.tr_with("session-pack-version-missing", &args))
    })
}

/// Les tailles d'un document écrit : pages, PDF et sources en octets.
struct Written {
    pages: usize,
    pdf: usize,
    sources: usize,
}

/// Rend `bundle` avec `widgets` et les résultats `results`, joint ses sources au PDF et écrit le tout
/// dans `output` (écriture atomique).
fn write_document(
    platform: &Platform,
    l: &Localizer,
    fonts: Fonts,
    (widgets, results): (&ProbedWidgets, &DeckResults),
    bundle: &SourceBundle,
    output: &Path,
) -> Result<Written> {
    let doc = pack_render::render(platform, l, fonts, widgets, (bundle, results.results(bundle)))?;
    write_rendered(platform, &doc.pdf()?, doc.page_count(), bundle, output)
}

/// Joint les sources de `bundle` à `pdf` et écrit le tout dans `output`.
///
/// `pdf` est son rendu de `pages` pages ; l'écriture est atomique.
fn write_rendered(
    platform: &Platform,
    pdf: &[u8],
    pages: usize,
    bundle: &SourceBundle,
    output: &Path,
) -> Result<Written> {
    let (zip, warning) = sources_zip(platform, bundle, output)?;
    let written = oku_slides_pdf::embed_sources(pdf, &zip)?;
    let pdf = written.len();
    platform.storage.write_atomic(output, written)?;
    if let Some(warning) = warning {
        tracing::warn!("{warning}");
    }
    Ok(Written { pages, pdf, sources: zip.len() })
}

/// The sources zip of `bundle`, written as an app save writes it into `output`, and the
/// warning to give once it is written when a base a tag pins is left out.
///
/// `[usage] store_in_deck` off leaves the agent usage ledger out.
fn sources_zip(platform: &Platform, bundle: &SourceBundle, output: &Path) -> Result<(Vec<u8>, Option<String>)> {
    let store = platform.bases().wrap_err_with(|| platform.localizer.tr("session-bases-unavailable"))?;
    let (zip, left_out) =
        bundle.to_zip_pinned(platform.settings.usage.store_in_deck, Some(&StoreFiles::new(&store)))?;
    Ok((zip, left_out_warning(&platform.localizer, &bundle.deck().tags_pinning(&left_out), output)))
}

/// The `cli-tag-bases-unsaved` warning for the file `output`, naming `tags`; `None` without tags.
fn left_out_warning(l: &Localizer, tags: &[&str], output: &Path) -> Option<String> {
    (!tags.is_empty()).then(|| {
        let path = output.display().to_string();
        l.tr_with("cli-tag-bases-unsaved", &[("path", path.into()), ("tags", tags.join(", ").into())])
    })
}

/// Registre de base des widgets, compilé depuis Typst une fois par processus
/// et partagé avec le rendu en mémoire ; le pack d'un deck passe par
/// [`pack_render`].
fn registry(fonts: &Fonts) -> Result<Arc<WidgetRegistry>> {
    Ok(oku_slides_render::Registries::new(fonts.clone()).get(&PackSet::default())?)
}

fn main() -> Result<()> {
    // Relancé en processus de rendu (`--render-worker`) : sert le tube, puis termine.
    oku_slides_render_worker::exit_if_worker();
    color_eyre::install()?;
    oku_slides_platform::telemetry::init();
    let platform = Platform::load()?;
    let l: &Localizer = &platform.localizer;
    let cli = Cli::from_arg_matches(&command(l).get_matches())?;
    let mut out = Out::new(l);
    match run(cli, &platform, &mut out) {
        // Un tube fermé (`oku-slides schema | head`) n'est pas une erreur.
        Err(e) if e.downcast_ref::<std::io::Error>().is_some_and(|io| io.kind() == std::io::ErrorKind::BrokenPipe) => {
            Ok(())
        }
        result => result,
    }
}

/// What `open_input` opens a deck for.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Open {
    /// `check`: a JSON deck is validated, and a pinned pack missing from the library is an issue.
    Check,
    /// `render`: a JSON deck reads and holds its data bases like a document, and a pinned pack missing
    /// from the library is an error: nothing falls back to the base pack.
    Render,
}

/// Opens the JSON deck or `.oku-slides.pdf` at `path` as `check` and `render` read it: the packs
/// the deck pins (or the current default ones) loaded, its widgets probed, its knowledge repaired
/// and lifted. The boolean is true when no issue was logged.
fn open_input(
    platform: &Platform,
    l: &Localizer,
    path: &Path,
    limits: SourceLimits,
    (base, purpose): (&Arc<WidgetRegistry>, Open),
) -> Result<(SourceBundle, ProbedWidgets, bool)> {
    let storage = &platform.storage;
    // The magic alone tells a PDF: it is read once, by `load_bundle`, never here too.
    let head = storage
        .read_head(path, 4)
        .wrap_err_with(|| l.tr_with("cli-reading", &[("path", path.display().to_string().into())]))?;
    if head.starts_with(b"%PDF") {
        // The read already validated the deck and repaired its knowledge, and logged both.
        return load_bundle(platform, l, path, limits, base);
    }
    let deck = read_deck(storage, l, path)?;
    let deck_dir = path.parent().map(Path::to_path_buf).unwrap_or_default();
    let library = PackLibrary::user(platform);
    let mut clean = true;
    let packs = match deck_pack(storage, &library, l, (&deck_dir, limits.total_bytes), &deck) {
        Ok(packs) => packs,
        // `check` reports the missing pack and goes on: its widgets are unknown.
        Err(e) if purpose == Open::Check => {
            tracing::warn!("{e}");
            clean = false;
            BTreeMap::new()
        }
        Err(e) => return Err(e),
    };
    // `check` reads without the data bases; `render` holds them for the run, as `load_bundle` does.
    let store = (purpose == Open::Render)
        .then(|| platform.bases().wrap_err_with(|| l.tr("session-bases-unavailable")))
        .transpose()?;
    if purpose == Open::Check {
        // The same repairs as on read, reported before `SourceBundle::new` makes them silently.
        clean &= log_issues(l, &normalize(deck.knowledge.clone()).1);
    }
    let (mut bundle, widgets) =
        sources_with_packs(platform, store.as_ref(), &library, base, deck, packs).map_err(|e| eyre!(e.localize(l)))?;
    // As `load_bundle` does: the deck is checked as the app opens it.
    let Lifted { dropped, warnings, .. } =
        lift_stored(&mut bundle, &ChartLabels::new(l)).map_err(|e| eyre!(e.localize(l)))?;
    // `&`, not `&&`: both lists are logged even when the first holds an issue.
    clean &= log_issues(l, &dropped) & log_issues(l, &warnings);
    if let Some(store) = &store {
        // Held for the run: another process's collection leaves the bases this one reads.
        store.lease(&bundle.bases)?;
    }
    if purpose == Open::Check {
        // A JSON deck has no assets to name: `render` leaves its validation to the render itself.
        clean &= report_issues(l, bundle.deck(), &widgets.registry, &BTreeMap::new());
    }
    Ok((bundle, widgets, clean))
}

/// `check`: validates the JSON deck or `.oku-slides.pdf` `deck` against the widgets of its packs,
/// then reports its knowledge: the repairs made on read, as issues, and the broken links, as warnings.
fn check(platform: &Platform, out: &mut Out<'_>, app_fonts: &Fonts, limits: SourceLimits, path: &Path) -> Result<()> {
    let l = out.localizer();
    let base = registry(app_fonts)?;
    let (bundle, widgets, clean) = open_input(platform, l, path, limits, (&base, Open::Check))?;
    // A list the lift refused stays inline: it renders, read-only, until bound to data.
    let clean = clean & log_issues(l, &inline_lists(bundle.deck(), &widgets.registry));
    let results = pack_render::results(platform, &bundle, &widgets)?;
    let deck = bundle.deck();
    // All report: a failed query is an issue of the deck.
    let valid = clean & log_issues(l, &results.issues(&bundle));
    knowledge_warnings(l, &bundle)?;
    if valid {
        out.line("cli-deck-valid", &[("slides", deck.slides.len().into())])?;
    }
    Ok(())
}

/// `render`: writes one SVG page per slide of `input` into `dir`.
///
/// The theme `theme` applies when given.
fn render(
    platform: &Platform,
    out: &mut Out<'_>,
    app_fonts: &Fonts,
    limits: SourceLimits,
    (input, dir): (&Path, &Path),
    theme: Option<&str>,
) -> Result<()> {
    let (storage, l) = (&platform.storage, out.localizer());
    let (mut bundle, widgets, _) = open_input(platform, l, input, limits, (&registry(app_fonts)?, Open::Render))?;
    let themes = ThemeLibrary::user(platform);
    adopt_theme(&themes, &mut bundle, l)?;
    if let Some(wanted) = theme {
        use_theme(&themes, &mut bundle, wanted, l)?;
    }
    let t = Instant::now();
    let results = pack_render::results(platform, &bundle, &widgets)?;
    log_issues(l, &results.issues(&bundle));
    let fonts = app_fonts.with(bundle.fonts.values().cloned());
    let doc = pack_render::render(platform, l, fonts, &widgets, (&bundle, results.results(&bundle)))?;
    let compile = t.elapsed();
    for w in doc.warnings() {
        tracing::warn!("{}", w.localize(l));
    }
    let t = Instant::now();
    for i in 0..doc.page_count() {
        storage.write(&dir.join(format!("page-{:02}.svg", i + 1)), doc.svg(i)?)?;
    }
    let svg = t.elapsed();
    storage.write(&dir.join("layout.json"), serde_json::to_string_pretty(doc.layout())?)?;
    out.line(
        "cli-rendered",
        &[
            ("pages", doc.page_count().into()),
            ("out", dir.display().to_string().into()),
            ("compile", ms(compile).into()),
            ("svg", ms(svg).into()),
        ],
    )?;
    Ok(())
}

/// Extracts the contents of `bundle` into `dir` (`open --out`).
///
/// The deck, assets, fonts, packs and knowledge base are written there.
fn extract_bundle(storage: &Storage, out: &mut Out<'_>, bundle: &SourceBundle, dir: &Path) -> Result<()> {
    let deck = bundle.deck();
    storage.write(&dir.join("deck.json"), deck.to_json()?)?;
    for (id, bytes) in bundle.assets.iter() {
        storage.write(&dir.join("assets").join(id.trim_start_matches("sha256:")), bytes.as_slice())?;
    }
    for (name, bytes) in &bundle.fonts {
        storage.write(&dir.join("fonts").join(name), bytes.as_slice())?;
    }
    // Each version goes in the folder of its kind: `widgets/<hex>/` or `layouts/<hex>/`.
    for (version, files) in &bundle.packs {
        let kind = files.kind();
        let at = dir.join(kind.files_dir()).join(version.hex());
        storage.write(&at.join(kind.manifest_file()), files.pack_json()?)?;
        for (name, source) in files.widgets() {
            storage.write(&at.join(kind.files_dir()).join(name.file_name()), source.as_bytes())?;
        }
    }
    export_knowledge(storage, out, bundle, dir)?;
    out.line("cli-extracted", &[("dir", dir.display().to_string().into())])?;
    Ok(())
}

/// `bench`: times `iterations` renders of the JSON deck `deck`.
///
/// The theme is the one the library resolves.
fn bench_cmd(
    platform: &Platform,
    out: &mut Out<'_>,
    app_fonts: Fonts,
    limits: SourceLimits,
    deck: &Path,
    iterations: usize,
) -> Result<()> {
    let (storage, l) = (&platform.storage, out.localizer());
    let base = registry(&app_fonts)?;
    let deck_dir = deck.parent().map(Path::to_path_buf).unwrap_or_default();
    let deck = read_deck(storage, l, deck)?;
    let library = PackLibrary::user(platform);
    let packs = deck_pack(storage, &library, l, (&deck_dir, limits.total_bytes), &deck)?;
    // A JSON deck embeds nothing: its theme is resolved by the library, or a Pro deck would be timed as Papier.
    let (mut bundle, _) =
        sources_with_packs(platform, None, &library, &base, deck.clone(), packs).map_err(|e| eyre!(e.localize(l)))?;
    let themes = ThemeLibrary::user(platform);
    adopt_theme(&themes, &mut bundle, l)?;
    let layer = sources_theme_layer(&themes, &bundle).map_err(|e| eyre!(e.localize(l)))?;
    bench::bench(out, deck, layer, app_fonts, iterations, limits)?;
    Ok(())
}

fn run(cli: Cli, platform: &Platform, out: &mut Out<'_>) -> Result<()> {
    let (storage, l) = (&platform.storage, out.localizer());
    let fonts = match cli.fonts.as_ref().or(platform.settings.paths.fonts.as_ref()) {
        Some(dir) => storage
            .read_fonts(dir)
            .wrap_err_with(|| l.tr_with("cli-reading", &[("path", dir.display().to_string().into())]))?,
        None => BTreeMap::new(),
    };
    let app_fonts = Fonts::new(fonts.values().cloned());
    let limits = SourceLimits {
        replica_bytes: platform.settings.sources.max_replica_bytes(),
        total_bytes: platform.settings.sources.max_sources_bytes(),
        compact_after_secs: platform.settings.sources.compact_after_secs(),
    };

    match cli.cmd {
        Cmd::Check { deck } => check(platform, out, &app_fonts, limits, &deck)?,
        Cmd::Render { input, out: dir, theme } => {
            render(platform, out, &app_fonts, limits, (&input, &dir), theme.as_deref())?;
        }
        Cmd::Save { deck, output, assets, embed_fonts, theme } => {
            let base = registry(&app_fonts)?;
            let deck_dir = deck.parent().map(Path::to_path_buf).unwrap_or_default();
            let deck = read_deck(storage, l, &deck)?;
            let library = PackLibrary::user(platform);
            let packs = deck_pack(storage, &library, l, (&deck_dir, limits.total_bytes), &deck)?;
            let store = platform.bases().wrap_err_with(|| l.tr("session-bases-unavailable"))?;
            let (mut bundle, widgets) = sources_with_packs(platform, Some(&store), &library, &base, deck, packs)
                .map_err(|e| eyre!(e.localize(l)))?;
            let themes = ThemeLibrary::user(platform);
            if let Some(wanted) = theme {
                use_theme(&themes, &mut bundle, &wanted, l)?;
            }
            adopt_theme(&themes, &mut bundle, l)?;
            if let Some(dir) = assets {
                for path in storage.list_files(&dir)? {
                    let id = bundle.add_asset(storage.read(&path)?);
                    out.line("cli-asset-added", &[("path", path.display().to_string().into()), ("id", id.into())])?;
                }
            }
            if embed_fonts {
                bundle.fonts = fonts;
            }
            report_issues(l, bundle.deck(), &widgets.registry, &bundle.assets);
            let results = pack_render::results(platform, &bundle, &widgets)?;
            log_issues(l, &results.issues(&bundle));
            bundle.results = results.cache(&bundle);
            let written = write_document(platform, l, app_fonts.clone(), (&widgets, &results), &bundle, &output)?;
            out.line(
                "cli-saved",
                &[
                    ("path", output.display().to_string().into()),
                    ("pages", written.pages.into()),
                    ("pdf", (written.pdf / 1024).into()),
                    ("sources", (written.sources / 1024).into()),
                ],
            )?;
        }
        Cmd::Open { input, out: extract } => {
            let (bundle, _, _) = load_bundle(platform, l, &input, limits, &registry(&app_fonts)?)?;
            let deck = bundle.deck();
            out.line(
                "cli-opened",
                &[
                    ("path", input.display().to_string().into()),
                    ("slides", deck.slides.len().into()),
                    ("assets", bundle.assets.len().into()),
                    ("fonts", bundle.fonts.len().into()),
                ],
            )?;
            if let Some(dir) = extract {
                extract_bundle(storage, out, &bundle, &dir)?;
            }
        }
        Cmd::Strip { input, output } => {
            let pdf = storage.read(&input)?;
            storage.write_atomic(&output, oku_slides_pdf::strip_sources(&pdf)?)?;
            out.line("cli-stripped", &[("path", output.display().to_string().into())])?;
        }
        Cmd::Import { input, mode, pack, theme, output, report, no_system_fonts, reference } => {
            let args = ImportArgs {
                input,
                mode,
                packs: pack,
                theme,
                output,
                report,
                system_fonts: !no_system_fonts,
                reference,
            };
            import::import(platform, out, &app_fonts, &args)?;
        }
        Cmd::Bench { deck, iterations } => bench_cmd(platform, out, app_fonts, limits, &deck, iterations)?,
        Cmd::Schema => out.data(&serde_json::to_string_pretty(&oku_slides_core::ops_schema()?)?)?,
        Cmd::Usage { decks, by, since, until, json } => {
            usage_cmd::usage(platform, out, &app_fonts, limits, &UsageArgs { decks, by, since, until, json })?;
        }
        Cmd::Serve { input, port, ui } => serve::serve(out, input.as_deref(), port, &ui, app_fonts, platform)?,
        Cmd::Replay { cmd } => replay::run(cmd, platform, out, app_fonts)?,
    }
    Ok(())
}

#[cfg(test)]
#[path = "main_tests.rs"]
mod main_tests;
