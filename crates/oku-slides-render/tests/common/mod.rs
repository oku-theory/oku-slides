//! Pack de widgets des tests de rendu : la frise de test (`fixtures/widgets/frise-test.typ`),
//! le plan à liste imbriquée (`fixtures/widgets/plan-test.typ`) et le rendu d'un deck d'une
//! slide avec un pack.

#![allow(dead_code)]

use std::collections::BTreeMap;
use std::sync::Arc;

use oku_slides_core::ops::{Op, apply_all};
use oku_slides_core::{
    DECK_VERSION, Deck, Namespace, PackFiles, PackKind, ThemePin, WidgetFile, WidgetRegistry,
    kinds::{base, essentiel},
    tokens::theme_layer,
};
use oku_slides_data::{DataId, Dataset, GivenIds, NewTable, new_id};
use oku_slides_render::{
    Compiled, ElementBox, Fonts, Layout, PackSet, PackWidgets, Renderer, builtin_component_defaults, builtin_pack_set,
    load_registry,
};
use serde_json::{Map, Value, json};

/// Source du widget de pack `frise` : liste `etapes` (date, texte), quatre étapes par défaut.
pub const FRISE_TEST: &str = include_str!("../../../../fixtures/widgets/frise-test.typ");

/// Source du widget de pack `plan` : étapes (`titre`) à tâches imbriquées (`texte`, `fait`).
pub const PLAN_TEST: &str = include_str!("../../../../fixtures/widgets/plan-test.typ");

/// Espace de noms des packs de test : leurs widgets s'appellent `test/<nom>`.
pub const TEST_NS: &str = "test";

/// Le pack de test qui porte le plan.
pub fn plan_pack() -> PackWidgets {
    pack("plan-test", &[("plan", PLAN_TEST)])
}

/// Un pack `id` d'espace de noms [`TEST_NS`], aux fichiers `files` (nom, source).
pub fn pack(id: &str, files: &[(&str, &str)]) -> PackWidgets {
    pack_in(id, TEST_NS, files)
}

/// Un pack de widgets `id` d'espace de noms `namespace`, aux fichiers `files` (nom, source).
pub fn pack_in(id: &str, namespace: &str, files: &[(&str, &str)]) -> PackWidgets {
    pack_of_kind(PackKind::Widgets, id, namespace, files)
}

/// Un pack de sorte `kind`, `id` d'espace de noms `namespace`, aux fichiers `files` (nom, source).
pub fn pack_of_kind(kind: PackKind, id: &str, namespace: &str, files: &[(&str, &str)]) -> PackWidgets {
    let namespace = Namespace::parse(namespace).unwrap_or_else(|| panic!("espace de noms invalide : {namespace}"));
    let files = files
        .iter()
        .map(|(n, s)| (WidgetFile::parse(n).unwrap_or_else(|| panic!("nom de widget invalide : {n}")), (*s).to_owned()))
        .collect();
    PackWidgets::new(id, namespace, kind, files).unwrap_or_else(|e| panic!("{e}"))
}

/// Le pack de test qui porte la frise.
pub fn frise_pack() -> PackWidgets {
    pack("frise-test", &[("frise", FRISE_TEST)])
}

/// Le kind d'un élément image.
pub const IMAGE_KIND: &str = base::IMAGE;
/// Le kind d'un élément texte.
pub const TEXT_KIND: &str = base::TEXT;

/// Un rendu aux packs intégrés : `base` et `essentiel`, sur la couche de leurs seuls défauts.
pub fn renderer() -> Renderer {
    let mut r = Renderer::with_builtins(Fonts::default()).unwrap_or_else(|e| panic!("{e}"));
    r.set_theme(Some(theme_tokens(None))).unwrap_or_else(|e| panic!("{e}"));
    r
}

/// The fonts shipped with the app, as `oku-slides --fonts` loads them.
pub fn app_fonts() -> Fonts {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/fonts");
    let files = std::fs::read_dir(dir).unwrap_or_else(|e| panic!("{dir} unreadable: {e}"));
    Fonts::new(files.filter_map(|f| {
        let path = f.ok()?.path();
        matches!(path.extension()?.to_str()?, "ttf" | "otf" | "ttc").then(|| std::fs::read(path).ok())?
    }))
}

/// Un rendu aux packs intégrés et à ceux de `set`, sur la couche des défauts des packs intégrés.
pub fn renderer_with(set: &PackSet) -> Renderer {
    let mut packs = set.packs().to_vec();
    packs.extend(builtin_pack_set().unwrap_or_else(|e| panic!("{e}")).packs().iter().cloned());
    let set = PackSet::new(packs).unwrap_or_else(|e| panic!("{e}"));
    let registry = Arc::new(load_registry(&Fonts::default(), &set).unwrap_or_else(|e| panic!("{e}")));
    let mut r = Renderer::new(Fonts::default()).unwrap_or_else(|e| panic!("{e}"));
    r.set_widgets(&set, registry).unwrap_or_else(|e| panic!("{e}"));
    r.set_theme(Some(theme_tokens(None))).unwrap_or_else(|e| panic!("{e}"));
    r
}

/// Rend un deck d'une slide `essentiel/content` dont les blocs sont `blocks`, avec les packs intégrés et `packs`.
pub fn compile_with_packs(packs: &[PackWidgets], blocks: &serde_json::Value) -> Compiled {
    let mut r = renderer_with(&PackSet::new(packs.to_vec()).unwrap_or_else(|e| panic!("{e}")));
    let deck = json!({
        "version": DECK_VERSION, "params": { "title": "T" },
        "slides": [{ "id": "s", "kind": essentiel::CONTENT, "params": { "blocks": blocks } }]
    });
    let deck = deck_with_data(deck);
    r.render(&deck, &BTreeMap::new()).unwrap_or_else(|e| panic!("{e}"))
}

/// Comme [`compile_with_packs`], pour la seule mise en page.
pub fn render_with_packs(packs: &[PackWidgets], blocks: &serde_json::Value) -> Layout {
    compile_with_packs(packs, blocks).layout().clone()
}

/// Rend un deck d'une slide `content` dont les blocs sont `blocks`, avec les widgets de `pack`.
pub fn compile_with_pack(pack: &PackWidgets, blocks: &serde_json::Value) -> Compiled {
    compile_with_packs(std::slice::from_ref(pack), blocks)
}

/// Comme [`compile_with_pack`], pour la seule mise en page.
pub fn render_with_pack(pack: &PackWidgets, blocks: &serde_json::Value) -> Layout {
    render_with_packs(std::slice::from_ref(pack), blocks)
}

/// Un deck d'une slide `essentiel/blank` dont le slot `elements` tient le seul `element`.
pub fn blank_with_element(element: &serde_json::Value) -> Deck {
    deck_with_data(json!({
        "version": DECK_VERSION,
        "slides": [{ "id": "s", "kind": essentiel::BLANK, "params": { "elements": [element] } }]
    }))
}

/// The deck `deck`, each inline `dataset` lifted into deck data `d1`, `d2`… named by a `data` ref.
///
/// Stored decks hold no `dataset` (ADR-0015); tests still write their tables as one.
pub fn deck_with_data(mut deck: Value) -> Deck {
    let mut tables = Vec::new();
    lift_datasets(&mut deck["slides"], &mut tables);
    if !tables.is_empty() {
        let mut holder = Deck::from_json(r#"{"slides":[]}"#).unwrap_or_else(|e| panic!("{e}"));
        let ops = tables
            .into_iter()
            .enumerate()
            .map(|(i, table)| {
                let id = format!("d{}", i + 1);
                let data = DataId::try_from(id.clone()).unwrap_or_else(|e| panic!("{e}"));
                Op::AddData { id: Some(data), name: id, label: None, table: Some(table), sql: None }
            })
            .collect();
        apply_all(&mut holder, ops, &frozen_registry()).unwrap_or_else(|e| panic!("{e:?}"));
        let stored: Value =
            serde_json::from_str(&holder.to_json().unwrap_or_else(|e| panic!("{e}"))).unwrap_or_else(|e| panic!("{e}"));
        deck["data"] = stored["data"].clone();
    }
    Deck::from_json(&deck.to_string()).unwrap_or_else(|e| panic!("deck invalide : {e}"))
}

/// Replaces each `dataset` under `v` by a `data` ref to the table pushed on `tables`.
fn lift_datasets(v: &mut Value, tables: &mut Vec<NewTable>) {
    match v {
        Value::Object(map) => {
            if let Some(dataset) = map.remove("dataset") {
                let dataset: Dataset = serde_json::from_value(dataset).unwrap_or_else(|e| panic!("{e}"));
                let mut table = NewTable::from_dataset(&dataset).table;
                table.fill_ids(None, &GivenIds::default(), &mut new_id);
                tables.push(table);
                map.insert("data".into(), json!(format!("d{}", tables.len())));
            }
            map.values_mut().for_each(|x| lift_datasets(x, tables));
        }
        Value::Array(items) => items.iter_mut().for_each(|x| lift_datasets(x, tables)),
        _ => {}
    }
}

/// Base registry, read from its frozen probe (`fixtures/widgets`): enough to add data.
pub fn frozen_registry() -> Arc<WidgetRegistry> {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../fixtures/widgets/builtin-registry.json");
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{e}"));
    let probe = serde_json::from_str(&text).unwrap_or_else(|e| panic!("{e}"));
    Arc::new(WidgetRegistry::from_probe(probe).unwrap_or_else(|e| panic!("{e}")))
}

/// La boîte de l'élément `id` sur la page 1.
pub fn box_of<'a>(layout: &'a Layout, id: &str) -> &'a ElementBox {
    layout.boxes_on(1).iter().find(|b| b.id == id).unwrap_or_else(|| panic!("pas de boîte {id} en page 1"))
}

/// The default tokens file, parsed.
pub fn default_tokens() -> Value {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../typst/oku-slides/src/default-tokens.json");
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{path} unreadable: {e}"));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("{path} invalid: {e}"))
}

/// The `<group>.<name>` token of the default theme layer; the default tokens when the layer holds no `<group>`.
fn layer_token(group: &str, name: &str) -> Value {
    theme_layer_token(None, group, name)
}

/// The `<group>.<name>` token of the layer of `theme` (the default layer for `None`); the default tokens when
/// the layer holds no `<group>`.
fn theme_layer_token(theme: Option<&str>, group: &str, name: &str) -> Value {
    let defaults = default_tokens();
    let tokens = theme_tokens(theme);
    tokens.get(group).unwrap_or(&defaults[group])[name].clone()
}

/// La taille `size.<name>` des jetons par défaut, en pt.
pub fn token_size(name: &str) -> f64 {
    default_tokens()["size"][name].as_f64().unwrap_or_else(|| panic!("size.{name} absent"))
}

/// The `space.<name>` token of the default theme layer, in the unit of the element boxes.
pub fn space_token(name: &str) -> f64 {
    layer_token("space", name).as_f64().unwrap_or_else(|| panic!("no space.{name} token"))
}

/// The `stroke.<name>` token (a thickness) of the default theme layer, in the unit of the element boxes.
pub fn stroke_token(name: &str) -> f64 {
    layer_token("stroke", name).as_f64().unwrap_or_else(|| panic!("no stroke.{name} token"))
}

/// The `color.<name>` token of the default theme layer as a lowercase `#rrggbb`.
pub fn color_token(name: &str) -> String {
    theme_color(None, name)
}

/// The `color.<name>` token of the layer of `theme` (the default layer for `None`) as a lowercase `#rrggbb`; a
/// theme without its own colors takes the default tokens.
pub fn theme_color(theme: Option<&str>, name: &str) -> String {
    theme_layer_token(theme, "color", name).as_str().unwrap_or_else(|| panic!("no color.{name} token")).to_lowercase()
}

/// The theme color `name` of `theme` (or `name` itself when it is a hex), as a lowercase `#rrggbb`.
///
/// With [`component_color`] and [`tone_palette`], an independent resolver written from the token files:
/// it checks the Typst one (`color-of`), so it must never call into it.
pub fn resolve_color(theme: &str, name: &str) -> String {
    if name.starts_with('#') { name.to_lowercase() } else { theme_color(Some(theme), name) }
}

/// The color the component token `component.<namespace>.<path>` of `theme` names (its pack default when the
/// theme does not set it), as a lowercase `#rrggbb`.
pub fn component_color(theme: &str, namespace: &str, path: &[&str]) -> String {
    let tokens = theme_tokens(Some(theme));
    let mut v = &tokens["component"][namespace];
    for key in path {
        v = &v[key];
    }
    let name = v.as_str().unwrap_or_else(|| panic!("{theme}: no component.{namespace}.{}", path.join(".")));
    resolve_color(theme, name)
}

/// The `#rrggbb` color as RGB bytes.
pub fn rgb(hex: &str) -> [u8; 3] {
    let byte = |i: usize| {
        u8::from_str_radix(hex.get(i..i + 2).unwrap_or_else(|| panic!("not #rrggbb: {hex}")), 16)
            .unwrap_or_else(|e| panic!("{hex}: {e}"))
    };
    [byte(1), byte(3), byte(5)]
}

/// The WCAG relative luminance of the `#rrggbb` color.
///
/// Deliberately copies the import crate's `pub(crate)` `luminance` (retrofit/color.rs, over oklab.rs's `linear`), which a test
/// crate cannot reach; keep the two formulas equal.
pub fn luminance(hex: &str) -> f64 {
    let channel = |byte: u8| {
        let c = f64::from(byte) / 255.0;
        if c <= 0.040_45 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
    };
    let [r, g, b] = rgb(hex);
    0.2126 * channel(r) + 0.7152 * channel(g) + 0.0722 * channel(b)
}

/// The WCAG contrast ratio of two `#rrggbb` colors, from 1 to 21, in either order.
///
/// Deliberately copies the import crate's `pub(crate)` `contrast`, like [`luminance`].
pub fn contrast(a: &str, b: &str) -> f64 {
    let (la, lb) = (luminance(a), luminance(b));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

/// The colors of a slide painted with an Essentiel tone, each a lowercase `#rrggbb`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Palette {
    /// Page fill.
    pub bg: String,
    /// Text and title.
    pub ink: String,
    /// Header and footer.
    pub muted: String,
    /// Kicker, title rule, list markers, links, chapter number.
    pub accent: String,
    /// Text on `accent`.
    pub on_accent: String,
    /// Rules drawn on the page.
    pub rule: String,
}

/// The palette of the Essentiel `tone` (`dark`, `accent`) on the built-in `theme`, with the deck `deck`.
///
/// An independent resolver (see [`resolve_color`]) that checks the palette Typst's `_tone` resolves.
/// Each key is the theme's `component.essentiel.tone.<tone>` override, else the Essentiel default, resolved
/// against the global colors: the default tokens, then the theme's, then the deck's `tokens.color`.
pub fn tone_palette(theme: &str, tone: &str, deck: Option<&Value>) -> Palette {
    let mut colors = default_tokens()["color"].as_object().cloned().unwrap_or_else(|| panic!("no default colors"));
    let layer = theme_tokens(Some(theme));
    let deck_colors = deck.and_then(|d| d["tokens"]["color"].as_object());
    for over in [layer.get("color").and_then(Value::as_object), deck_colors].into_iter().flatten() {
        colors.extend(over.iter().map(|(k, v)| (k.clone(), v.clone())));
    }
    let keys = &layer["component"]["essentiel"]["tone"][tone];
    let key = |name: &str| {
        let mut v = keys[name].as_str().unwrap_or_else(|| panic!("{theme}: tone {tone} has no {name}")).to_owned();
        // A color name resolves to another token until it is a hex; a cycle would not end.
        for _ in 0..=colors.len() {
            if v.starts_with('#') {
                return v.to_lowercase();
            }
            v = colors
                .get(&v)
                .and_then(Value::as_str)
                .unwrap_or_else(|| panic!("{theme}: tone {tone} key {name} names the unknown color {v}"))
                .to_owned();
        }
        panic!("{theme}: tone {tone} key {name} never reaches a hex")
    };
    Palette {
        bg: key("bg"),
        ink: key("ink"),
        muted: key("muted"),
        accent: key("accent"),
        on_accent: key("on-accent"),
        rule: key("rule"),
    }
}

/// The fill colors of the SVG, lowercase, each once.
pub fn fills(svg: &str) -> Vec<String> {
    let mut out: Vec<String> = svg
        .to_lowercase()
        .split("fill=\"#")
        .skip(1)
        .filter_map(|rest| rest.get(..6).map(|hex| format!("#{hex}")))
        .collect();
    out.sort();
    out.dedup();
    out
}

/// Les thèmes intégrés, par espace de noms (fichiers `typst/oku-slides/themes/<nom>.json`).
pub const BUILTIN_THEMES: [&str; 5] = ["papier", "pro", "neutre", "editorial", "nocturne"];

/// Le `theme.json` d'un thème intégré (`papier`, `pro`, `neutre`), lu dans la bibliothèque Typst.
fn theme_json(name: &str) -> String {
    let path = format!("{}/../../typst/oku-slides/themes/{name}.json", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path} illisible : {e}"))
}

/// Les jetons propres d'un thème intégré (son `tokens`), sans les défauts des packs.
pub fn own_theme_tokens(name: &str) -> Map<String, Value> {
    let theme: Value = serde_json::from_str(&theme_json(name)).unwrap_or_else(|e| panic!("thème invalide : {e}"));
    theme["tokens"].as_object().cloned().unwrap_or_else(|| panic!("{name} sans jetons"))
}

/// La couche `/theme.json` du rendu : les défauts de composant des packs intégrés,
/// puis les jetons du thème `name` ; sans thème, les seuls défauts des packs.
pub fn theme_tokens(name: Option<&str>) -> Map<String, Value> {
    let packs = builtin_component_defaults().unwrap_or_else(|e| panic!("{e}"));
    let own = name.map(own_theme_tokens);
    theme_layer(packs.iter().map(|(ns, d)| (ns, d.clone())), own.as_ref())
}

/// La version d'un thème intégré : son `theme.json`, sans widget.
pub fn theme_files(name: &str) -> PackFiles {
    PackFiles::theme_from_bytes(theme_json(name).as_bytes()).unwrap_or_else(|| panic!("{name} invalide"))
}

/// L'épinglage d'un thème intégré : son id et la version de son `theme.json`, sans parent.
pub fn theme_pin(name: &str) -> ThemePin {
    let files = theme_files(name);
    let id = files.manifest()["id"].as_str().and_then(|s| s.parse().ok()).unwrap_or_else(|| panic!("{name} sans id"));
    ThemePin { id, version: files.version(), extends: Vec::new() }
}

/// Les épinglages `themes` d'un deck sur le thème intégré `name` (sa fermeture : lui seul).
pub fn theme_pins(name: &str) -> BTreeMap<Namespace, ThemePin> {
    let ns = Namespace::parse(name).unwrap_or_else(|| panic!("espace de noms invalide : {name}"));
    BTreeMap::from([(ns, theme_pin(name))])
}

/// Le nom du thème intégré d'espace de noms `theme` ; `None` sans thème.
pub fn theme_name(theme: Option<&Namespace>) -> Option<&'static str> {
    let theme = theme?;
    BUILTIN_THEMES.into_iter().find(|n| *n == theme.as_str())
}

/// Page `page` as RGBA, 1 px per pt: (pixels, width).
pub fn pixels_of(c: &Compiled, page: usize) -> (Vec<[u8; 4]>, usize) {
    let png = c.png(page, 1.0).unwrap_or_else(|e| panic!("{e}"));
    let mut reader = png::Decoder::new(std::io::Cursor::new(png)).read_info().unwrap_or_else(|e| panic!("{e}"));
    let mut buf = vec![0; reader.output_buffer_size().unwrap_or_else(|| panic!("unknown PNG size"))];
    let info = reader.next_frame(&mut buf).unwrap_or_else(|e| panic!("{e}"));
    let channels = info.line_size / info.width as usize;
    let px = buf[..info.line_size * info.height as usize]
        .chunks(channels)
        .map(|p| {
            let mut out = [255; 4];
            out[..channels.min(4)].copy_from_slice(&p[..channels.min(4)]);
            out
        })
        .collect();
    (px, info.width as usize)
}

/// Page 1 as RGBA, 1 px per pt: (pixels, width).
pub fn pixels(c: &Compiled) -> (Vec<[u8; 4]>, usize) {
    pixels_of(c, 0)
}

/// Columns of page 1 holding `color` (`#rrggbb`) inside the page rectangle `x` × `y`, in pt.
///
/// At 1 px per pt, a pixel holds the color when no channel is more than 40 away. Runs are
/// `(first, last)` pixel columns, inclusive, from the page's left edge.
pub fn color_columns(c: &Compiled, color: &str, x: (f64, f64), y: (f64, f64)) -> Vec<(usize, usize)> {
    let want = rgb(color);
    let px_of = |v: f64| oku_slides_core::num::trunc_usize(v.round());
    let (px, width) = pixels(c);
    let holds = |p: [u8; 4]| p.iter().zip(want).all(|(have, want)| have.abs_diff(want) <= 40);
    let mut runs: Vec<(usize, usize)> = Vec::new();
    let hit = |col: usize| (px_of(y.0)..px_of(y.1)).any(|row| holds(px[row * width + col]));
    for col in (px_of(x.0)..px_of(x.1)).filter(|&col| hit(col)) {
        match runs.last_mut() {
            Some(last) if last.1 + 1 == col => last.1 = col,
            _ => runs.push((col, col)),
        }
    }
    runs
}

/// The pixel is a clear red.
pub fn is_red(p: [u8; 4]) -> bool {
    p[0] > 200 && p[1] < 80 && p[2] < 80
}

/// Ink runs of page 1 inside the box of element `id`, along one axis, relative to the box.
///
/// At 1 px per pt, a pixel is ink when it differs from the page's top-left pixel. With
/// `along_x`, each run is a span of columns holding ink; otherwise a span of rows. Runs are
/// `(first, last)`, inclusive, in px from the box's left or top edge.
pub fn ink_runs(c: &Compiled, id: &str, along_x: bool) -> Vec<(usize, usize)> {
    let frame = box_of(c.layout(), id);
    let px_of = |v: f64| oku_slides_core::num::trunc_usize(v.round());
    let (left, top) = (px_of(frame.x), px_of(frame.y));
    let (across_x, across_y) = (left..left + px_of(frame.w), top..top + px_of(frame.h));
    let (px, width) = pixels(c);
    let bg = px[0];
    let inked = |p: [u8; 4]| p.iter().zip(bg).any(|(channel, page)| channel.abs_diff(page) > 40);
    let (origin, outer, inner) = if along_x { (left, across_x, across_y) } else { (top, across_y, across_x) };
    let hit = |line: usize| {
        inner.clone().any(|cross| inked(if along_x { px[cross * width + line] } else { px[line * width + cross] }))
    };
    let mut runs: Vec<(usize, usize)> = Vec::new();
    for line in outer.filter(|&line| hit(line)).map(|line| line - origin) {
        match runs.last_mut() {
            Some(last) if last.1 + 1 == line => last.1 = line,
            _ => runs.push((line, line)),
        }
    }
    runs
}
