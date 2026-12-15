//! Le monde Typst d'Oku Slides : un système de fichiers virtuel (bibliothèque
//! embarquée, deck, assets) et un jeu de polices fixe, sans polices système.

use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;

use typst::diag::{FileError, FileResult, SourceDiagnostic};
use typst::foundations::{Bytes, Datetime, Duration};
use typst::syntax::{DiagSpan, FileId, RootedPath, Source, VirtualPath, VirtualRoot};
use typst::text::{Font, FontBook};
use typst::utils::LazyHash;
use typst::{Library, LibraryExt, World, WorldExt};

use oku_slides_core::{Deck, WidgetRegistry};

use snafu::ResultExt;

use oku_slides_chart::ChartLabels;
use oku_slides_i18n::Localizer;

use crate::charts::{Charts, DEFAULT_SIZE, ERROR_FIELD, SVG_FIELD, UndrawnChart, chart_ink, text_sizes};
use crate::diagnostic::{Diagnostic, Severity, SourceAt};
use crate::error::{DeckJsonSnafu, PathSnafu, RenderError};
use crate::fonts::Fonts;
use crate::palette::{body_font, chart_palette};
use crate::registry::PackSet;
use crate::tints::{Colors, TINT_FIELD, Tints};

macro_rules! lib_files {
    ($($path:literal),* $(,)?) => {
        &[$(($path, include_str!(concat!("../../../typst/oku-slides/", $path)))),*]
    };
}

/// Les sources Typst de la bibliothèque `oku-slides`, embarquées.
const LIBRARY: &[(&str, &str)] = lib_files!(
    "lib.typ",
    "src/tokens.typ",
    "src/core.typ",
    "src/slides.typ",
    "src/content.typ",
    "src/zone.typ",
    "src/numbers.typ",
    "src/params.typ",
    "src/widget.typ",
    "src/data.typ",
    "src/effects.typ",
);

/// Les données JSON de la bibliothèque (jetons par défaut, thèmes intégrés), lues par `json()`.
const LIBRARY_DATA: &[(&str, &[u8])] = &[
    ("src/default-tokens.json", include_bytes!("../../../typst/oku-slides/src/default-tokens.json")),
    ("themes/papier.json", include_bytes!("../../../typst/oku-slides/themes/papier.json")),
    ("themes/pro.json", include_bytes!("../../../typst/oku-slides/themes/pro.json")),
    ("themes/neutre.json", include_bytes!("../../../typst/oku-slides/themes/neutre.json")),
    ("themes/editorial.json", include_bytes!("../../../typst/oku-slides/themes/editorial.json")),
    ("themes/nocturne.json", include_bytes!("../../../typst/oku-slides/themes/nocturne.json")),
];

pub(crate) fn file_id(path: &str) -> Result<FileId, RenderError> {
    let vpath = VirtualPath::new(path).context(PathSnafu { path })?;
    Ok(FileId::new(RootedPath::new(VirtualRoot::Project, vpath)))
}

/// Source principale : importe la bibliothèque et les widgets de chaque pack
/// (le noyau n'en a aucun), sous leur nom qualifié, et rend `/deck.json` avec les jetons de
/// `/theme.json` si un thème est posé (`has_theme`).
/// `assets` : empreintes (hex) des assets disponibles.
/// `labels` : textes des cadres de repli (échappés ici, pas du code).
fn main_source<'a>(has_theme: bool, packs: &PackSet, assets: impl Iterator<Item = &'a str>, labels: &Labels) -> String {
    let theme = if has_theme { r#"json("/theme.json")"# } else { "none" };
    // Un tableau Typst à un élément s'écrit `("x",)` : chaque entrée finit par une virgule.
    let mut available = String::from("(");
    for hex in assets {
        available.push('"');
        available.push_str(hex);
        available.push_str("\",");
    }
    available.push(')');
    let missing = typst_string(&labels.missing_image);
    let chart_failed = typst_string(&labels.chart_failed);
    // A pack's identifier is checked (`PackWidgets::new`): it can
    // go into a path.
    // Writing to a `String` never fails: the `fmt::Result` is ignored.
    let mut pack_import = String::new();
    let mut registries = Vec::new();
    for (i, p) in packs.packs().iter().enumerate() {
        let _ = writeln!(pack_import, "#import \"{}\": registry as pack-registry-{i}", p.path());
        registries.push(format!("pack-registry-{i}"));
    }
    // Sans pack, un registre vide : chaque slide rend le cadre « slide inconnue ».
    let registry = if registries.is_empty() { "()".to_owned() } else { registries.join(" + ") };
    format!(
        r#"#import "/oku-slides/lib.typ": *
{pack_import}#let available = {available}
#let fallback(label) = rect(width: 100%, height: 100%, fill: luma(230),
  align(center + horizon, text(size: 20pt, fill: luma(90), label)))
#let load-image(e, asset: none, fit: "cover", chart: false, flow: false, focus: (50, 50), zoom: 100) = {{
  if chart {{
    if "{svg_field}" not in e {{ fallback(e.at("{error_field}", default: {chart_failed})) }}
    else if "frame" in e {{
      image("/charts/" + e.at("{svg_field}") + ".svg", width: 100%, height: 100%, fit: "contain")
    }} else {{
      // Dans le flux : toute la largeur, sans dépasser la hauteur disponible.
      layout(size => {{
        let h = size.width * {aspect}
        if size.height < h {{ h = size.height }}
        image("/charts/" + e.at("{svg_field}") + ".svg", width: 100%, height: h, fit: "contain")
      }})
    }}
  }} else {{
    let hex = if asset == none {{ "" }} else {{ asset.trim("sha256:", at: start) }}
    if hex in available {{
      // A recolored copy (made by the host before the render) replaces the asset itself.
      let path = if "{tint_field}" in e {{ "/tints/" + e.at("{tint_field}") + ".png" }} else {{ "/assets/" + hex }}
      // A focal point or a zoom crops a `cover` image; the default framing draws it as is.
      let crops = fit == "cover" and (focus != (50, 50) or zoom != 100)
      if flow {{
        // Le widget le demande : dans le flux, à ses proportions (toute la largeur,
        // sans dépasser la hauteur disponible).
        layout(size => {{
          let h = measure(image(path, width: size.width)).height
          if size.height < h {{ h = size.height }}
          if crops {{
            crop-image((..a) => image(path, ..a), (width: size.width, height: h), focus-x: focus.at(0), focus-y: focus.at(1), zoom: zoom)
          }} else {{ image(path, width: 100%, height: h, fit: fit) }}
        }})
      }} else if crops {{
        layout(size => crop-image((..a) => image(path, ..a), size, focus-x: focus.at(0), focus-y: focus.at(1), zoom: zoom))
      }} else {{ image(path, width: 100%, height: 100%, fit: fit) }}
    }} else {{ fallback({missing}) }}
  }}
}}
#render-deck(json("/deck.json"), theme: {theme}, image-loader: load-image,
  widgets: by-name({registry}))
"#,
        svg_field = SVG_FIELD,
        tint_field = TINT_FIELD,
        error_field = ERROR_FIELD,
        aspect = DEFAULT_SIZE.height / DEFAULT_SIZE.width,
    )
}

/// Textes des cadres de repli, dans la langue de l'utilisateur.
#[derive(Debug)]
struct Labels {
    missing_image: String,
    chart_failed: String,
}

impl Default for Labels {
    fn default() -> Self {
        let l = oku_slides_i18n::english();
        Self { missing_image: l.tr("render-missing-image"), chart_failed: l.tr("render-chart-failed") }
    }
}

/// Littéral de chaîne Typst : guillemets et barres obliques échappés.
fn typst_string(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Empreinte (hex) d'un identifiant d'asset `sha256:<hex>`. Tout autre
/// identifiant est refusé : il deviendrait un chemin et un littéral Typst.
fn asset_hex(id: &str) -> Option<&str> {
    let hex = id.strip_prefix("sha256:").unwrap_or(id);
    (!hex.is_empty() && hex.bytes().all(|b| b.is_ascii_hexdigit())).then_some(hex)
}

pub(crate) struct OkuSlidesWorld {
    library: LazyHash<Library>,
    fonts: Fonts,
    /// Source principale, recréée quand le thème ou les assets changent.
    main: Source,
    /// Bibliothèque `oku-slides`, embarquée.
    sources: HashMap<FileId, Source>,
    deck_id: FileId,
    deck: Bytes,
    /// Jetons du thème (JSON), servis sous `/theme.json` ; `None` : pas de thème.
    theme: Option<Bytes>,
    theme_id: FileId,
    /// Assets du dernier deck reçu, pour refaire la source principale.
    hexes: Vec<String>,
    labels: Labels,
    /// Widgets des packs : fichiers sous /packs/<id>/<dossier>/, assemblage sous /packs/<id>/<dossier>.typ.
    packs: PackSet,
    charts: Charts,
    /// Recolored copies of assets (`/tints/<key>.png`), made by the render worker.
    tints: Tints,
    /// Assets par fichier (`/assets/<hex>`). Leur identifiant est l'empreinte
    /// de leur contenu : un asset déjà là n'est jamais recopié.
    assets: HashMap<FileId, Bytes>,
    /// Données JSON de la bibliothèque, par fichier.
    data: HashMap<FileId, Bytes>,
}

impl OkuSlidesWorld {
    pub fn new(fonts: Fonts) -> Result<Self, RenderError> {
        let mut sources = HashMap::new();
        for (path, text) in LIBRARY {
            let id = file_id(&format!("/oku-slides/{path}"))?;
            sources.insert(id, Source::new(id, (*text).to_owned()));
        }
        let mut data = HashMap::new();
        for (path, bytes) in LIBRARY_DATA {
            data.insert(file_id(&format!("/oku-slides/{path}"))?, Bytes::new(*bytes));
        }
        let main_id = file_id("/main.typ")?;
        Ok(Self {
            library: LazyHash::new(Library::default()),
            fonts,
            main: Source::new(main_id, main_source(false, &PackSet::default(), std::iter::empty(), &Labels::default())),
            sources,
            deck_id: file_id("/deck.json")?,
            deck: Bytes::new(br#"{"slides":[]}"#.as_slice()),
            theme: None,
            theme_id: file_id("/theme.json")?,
            hexes: Vec::new(),
            labels: Labels::default(),
            packs: PackSet::default(),
            charts: Charts::default(),
            tints: Tints::default(),
            assets: HashMap::new(),
            data,
        })
    }

    /// Remplace le deck et les assets. La bibliothèque et les assets déjà
    /// chargés restent en place ; un identifiant d'asset invalide est ignoré.
    pub fn set_deck(
        &mut self,
        deck: &Deck,
        assets: &BTreeMap<String, Vec<u8>>,
        registry: &WidgetRegistry,
    ) -> Result<(), RenderError> {
        let mut hexes = Vec::with_capacity(assets.len());
        let mut wanted: HashMap<FileId, &Vec<u8>> = HashMap::with_capacity(assets.len());
        for (id, bytes) in assets {
            let Some(hex) = asset_hex(id) else {
                tracing::warn!(asset = %id, "identifiant d'asset refusé");
                continue;
            };
            wanted.insert(file_id(&format!("/assets/{hex}"))?, bytes);
            hexes.push(hex);
        }
        self.assets.retain(|id, _| wanted.contains_key(id));
        for (id, bytes) in wanted {
            self.assets.entry(id).or_insert_with(|| Bytes::new(bytes.clone()));
        }
        let mut json = serde_json::to_value(deck).context(DeckJsonSnafu)?;
        // The knowledge bundle is for the agent, never for Typst: keep it out of `/deck.json`.
        if let Some(object) = json.as_object_mut() {
            object.remove("knowledge");
        }
        crate::tables::sanitize(&mut json, registry);
        self.charts.attach(&mut json, &self.fonts, registry)?;
        self.attach_tints(&mut json, registry)?;
        self.deck = Bytes::new(serde_json::to_vec(&json).context(DeckJsonSnafu)?);

        self.hexes = hexes.into_iter().map(str::to_owned).collect();
        self.refresh_main();
        Ok(())
    }

    /// Textes des cadres de repli et libellés des graphiques ; les
    /// graphiques du deck courant sont redessinés.
    pub fn set_language(&mut self, l: &Localizer, registry: &WidgetRegistry) -> Result<(), RenderError> {
        self.labels = Labels { missing_image: l.tr("render-missing-image"), chart_failed: l.tr("render-chart-failed") };
        self.charts.set_labels(ChartLabels::new(l), l.locale());
        self.redraw_charts(registry)
    }

    /// Widgets des packs (ou aucun) : leurs sources sont servies, la source
    /// principale les importe, et les graphiques du deck courant sont
    /// redessinés selon `registry`.
    pub(crate) fn set_packs(&mut self, packs: &PackSet, registry: &WidgetRegistry) -> Result<(), RenderError> {
        let old = std::mem::take(&mut self.packs);
        for (path, _) in old.sources() {
            self.sources.remove(&file_id(&path)?);
        }
        for (path, text) in packs.sources() {
            self.add_source(&path, text)?;
        }
        self.packs = packs.clone();
        self.redraw_charts(registry)
    }

    /// The deck Typst reads (`/deck.json`), as JSON.
    #[cfg(test)]
    pub(crate) fn deck_json(&self) -> serde_json::Value {
        serde_json::from_slice(&self.deck).unwrap_or_default()
    }

    /// The SVG drawn for the chart under `key`.
    #[cfg(test)]
    pub(crate) fn chart_svg(&self, key: &str) -> Option<String> {
        let id = file_id(&format!("/charts/{key}.svg")).ok()?;
        self.charts.file(id).map(|b| String::from_utf8_lossy(b).into_owned())
    }

    /// Redraws the current deck's charts and rebuilds the main source.
    fn redraw_charts(&mut self, registry: &WidgetRegistry) -> Result<(), RenderError> {
        let mut json: serde_json::Value = serde_json::from_slice(&self.deck).context(DeckJsonSnafu)?;
        self.charts.attach(&mut json, &self.fonts, registry)?;
        self.attach_tints(&mut json, registry)?;
        self.deck = Bytes::new(serde_json::to_vec(&json).context(DeckJsonSnafu)?);
        self.refresh_main();
        Ok(())
    }

    /// One warning per element whose recolor failed in the last attach.
    pub(crate) fn tint_diagnostics(&self) -> Vec<Diagnostic> {
        self.tints.diagnostics()
    }

    /// Makes the recolored copies the deck asks for, in the theme's colors.
    fn attach_tints(&mut self, json: &mut serde_json::Value, registry: &WidgetRegistry) -> Result<(), RenderError> {
        let assets = &self.assets;
        self.tints.attach(json, registry, |hex| assets.get(&file_id(&format!("/assets/{hex}")).ok()?))
    }

    /// Jetons du thème (ou aucun) ; les graphiques du deck courant sont redessinés.
    pub(crate) fn set_theme(
        &mut self,
        tokens: Option<serde_json::Map<String, serde_json::Value>>,
        registry: &WidgetRegistry,
    ) -> Result<(), RenderError> {
        self.theme = match tokens {
            Some(map) => Some(Bytes::new(serde_json::to_vec(&map).context(DeckJsonSnafu)?)),
            None => None,
        };
        self.redraw_charts(registry)
    }

    /// Ce qu'une compilation dit des graphiques : les jetons résolus du
    /// thème (palette, police `font.body`, tailles de texte) et les boîtes
    /// `(élément, largeur, hauteur)`. Si l'un d'eux change pour un graphique,
    /// les graphiques du deck courant sont redessinés ; `true` dans ce cas.
    pub(crate) fn fit_charts<'a>(
        &mut self,
        tokens: Option<&serde_json::Value>,
        boxes: impl IntoIterator<Item = (&'a str, f64, f64)>,
        registry: &WidgetRegistry,
    ) -> Result<bool, RenderError> {
        let palette = tokens.map(chart_palette).unwrap_or_default();
        let font = tokens.and_then(body_font);
        let ink = tokens.map(chart_ink).transpose()?.flatten();
        let repainted = self.charts.set_palette(palette)
            | self.charts.set_font(font)
            | self.charts.set_text_sizes(tokens.and_then(text_sizes))
            | self.charts.set_ink(ink);
        let resized = self.charts.set_measured(boxes);
        let recolored = self.tints.set_colors(tokens.and_then(Colors::of_tokens));
        if !(repainted || resized || recolored) {
            return Ok(false);
        }
        self.redraw_charts(registry)?;
        Ok(true)
    }

    pub(crate) fn chart_palette(&self) -> &[String] {
        self.charts.palette()
    }

    /// The current deck's charts that could not be drawn.
    pub(crate) fn undrawn_charts(&self) -> &[UndrawnChart] {
        self.charts.undrawn()
    }

    /// Refait la source principale si elle a changé (Typst garde son cache sinon).
    fn refresh_main(&mut self) {
        let text = main_source(self.theme.is_some(), &self.packs, self.hexes.iter().map(String::as_str), &self.labels);
        if self.main.text() != text {
            self.main.replace(&text);
        }
    }

    pub(crate) fn source_of(&self, id: FileId) -> Option<&Source> {
        if id == self.main.id() { Some(&self.main) } else { self.sources.get(&id) }
    }

    /// Remplace la source principale (sonde du registre).
    pub(crate) fn set_main_text(&mut self, text: &str) {
        if self.main.text() != text {
            self.main.replace(text);
        }
    }

    /// Ajoute une source Typst au système de fichiers virtuel.
    pub(crate) fn add_source(&mut self, path: &str, text: String) -> Result<(), RenderError> {
        let id = file_id(path)?;
        self.sources.insert(id, Source::new(id, text));
        Ok(())
    }

    /// Fichier, ligne et colonne d'un emplacement de source, s'il est connu.
    pub(crate) fn source_at(&self, span: impl Into<DiagSpan>) -> Option<SourceAt> {
        let span = span.into();
        let id = span.id()?;
        let range = self.range(span)?;
        let source = self.source_of(id)?;
        let (line, column) = source.lines().byte_to_line_column(range.start)?;
        Some(SourceAt { path: id.vpath().get_without_slash().to_string(), line: line + 1, column: column + 1 })
    }

    /// Un message de Typst, avec sa place (`fichier:ligne`) et sa colonne.
    pub(crate) fn diagnostic(&self, d: &SourceDiagnostic) -> Diagnostic {
        let at = self.source_at(d.span);
        Diagnostic {
            severity: match d.severity {
                typst::diag::Severity::Error => Severity::Error,
                typst::diag::Severity::Warning => Severity::Warning,
            },
            place: at.as_ref().map(|a| format!("{}:{}", a.path, a.line)),
            message: d.message.to_string(),
            hints: d.hints.iter().map(|h| h.v.to_string()).collect(),
            at,
            cause: None,
        }
    }
}

impl World for OkuSlidesWorld {
    fn library(&self) -> &LazyHash<Library> {
        &self.library
    }

    fn book(&self) -> &LazyHash<FontBook> {
        self.fonts.book()
    }

    fn main(&self) -> FileId {
        self.main.id()
    }

    fn source(&self, id: FileId) -> FileResult<Source> {
        self.source_of(id).cloned().ok_or_else(|| FileError::NotFound(id.vpath().get_with_slash().into()))
    }

    fn file(&self, id: FileId) -> FileResult<Bytes> {
        if id == self.deck_id {
            return Ok(self.deck.clone());
        }
        if id == self.theme_id
            && let Some(theme) = &self.theme
        {
            return Ok(theme.clone());
        }
        if let Some(b) = self.assets.get(&id).or_else(|| self.charts.file(id)).or_else(|| self.tints.file(id)) {
            return Ok(b.clone());
        }
        if let Some(b) = self.data.get(&id) {
            return Ok(b.clone());
        }
        if let Some(s) = self.source_of(id) {
            return Ok(Bytes::from_string(s.text().to_owned()));
        }
        Err(FileError::NotFound(id.vpath().get_with_slash().into()))
    }

    fn font(&self, index: usize) -> Option<Font> {
        self.fonts.get(index)
    }

    fn today(&self, offset: Option<Duration>) -> Option<Datetime> {
        let utc = time::OffsetDateTime::now_utc();
        let date = match offset {
            // Heure locale si le système la donne, sinon UTC.
            None => time::OffsetDateTime::now_local().unwrap_or(utc).date(),
            Some(o) => (utc + time::Duration::seconds_f64(o.hours() * 3600.0)).date(),
        };
        Datetime::from_ymd(date.year(), u8::from(date.month()), date.day())
    }
}

#[cfg(test)]
#[path = "world_tests.rs"]
mod world_tests;
