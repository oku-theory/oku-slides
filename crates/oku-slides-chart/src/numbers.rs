//! Format des nombres selon la langue du deck, et non celle de l'interface :
//! le rendu est le même pour chaque collaborateur.
//!
//! Séparateur décimal et séparateur des milliers, posés seulement à partir
//! de 10 000 (règle typographique française, appliquée à toutes les langues) ;
//! un graphique les pose dès 1 000 ([`NumberFormat::from_thousands`]), pour
//! que ses graduations et ses étiquettes s'écrivent pareil.
//! Négatifs : signe moins typographique « − » (U+2212) dans toutes les
//! langues, comme Typst. Langue inconnue ou absente : point décimal, pas de groupes.
//! Miroir Typst : `typst/oku-slides/src/numbers.typ` ; interface :
//! `ui/src/table/numbers.ts`.

use std::collections::HashSet;

use serde_json::Value as Json;

use crate::model::{ChartKind, ChartModel};
use crate::option::ChartOption;
use oku_slides_data::format_number;

/// Espace fine insécable (français).
const NARROW_NBSP: char = '\u{202F}';
/// Espace insécable (polonais, ukrainien, russe).
const NBSP: char = '\u{00A0}';

/// Partie entière à partir de laquelle les milliers sont groupés.
const GROUP_FROM_DIGITS: usize = 5;

/// Idem pour un graphique : les milliers y sont groupés dès 4 chiffres.
const CHART_GROUP_FROM_DIGITS: usize = 4;

/// Séparateur des milliers d'un nombre que charts-rs écrit en anglais (`{t}`).
const ENGINE_GROUP: char = ',';

/// Signe moins typographique, celui que Typst écrit.
const MINUS: char = '\u{2212}';

/// Séparateur entre le nom et la valeur d'une étiquette (« {a}: {d} » des secteurs).
const NAME_VALUE: &str = ": ";

/// Unité qu'un moteur accole à un nombre (parts des secteurs : « 40% »).
const PERCENT: char = '%';

/// Séparateurs d'une langue : décimal et milliers (`None` : pas de groupes).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct NumberFormat {
    decimal: char,
    group: Option<char>,
    /// Chiffres de la partie entière à partir desquels les milliers sont groupés.
    group_from: usize,
}

impl Default for NumberFormat {
    /// Point décimal, pas de groupes : l'écriture des nombres sans langue.
    fn default() -> Self {
        Self { decimal: '.', group: None, group_from: GROUP_FROM_DIGITS }
    }
}

impl NumberFormat {
    /// Format of the language `lang`, a BCP 47 tag.
    ///
    /// For example "fr", "de-CH" or "`pt_BR`".
    #[must_use]
    pub fn for_lang(lang: Option<&str>) -> Self {
        let subtag = lang.and_then(|l| l.split(['-', '_']).next()).unwrap_or_default().to_ascii_lowercase();
        let (decimal, group) = match subtag.as_str() {
            "fr" => (',', NARROW_NBSP),
            "en" | "ja" | "ko" | "zh" | "th" | "hi" | "bn" | "ar" => ('.', ','),
            "de" | "nl" | "it" | "es" | "pt" | "tr" | "vi" => (',', '.'),
            "pl" | "uk" | "ru" => (',', NBSP),
            _ => return Self::default(),
        };
        Self { decimal, group: Some(group), group_from: GROUP_FROM_DIGITS }
    }

    /// The same format, grouping thousands from 1 000 (a chart's way).
    #[must_use]
    pub fn from_thousands(self) -> Self {
        Self { group_from: CHART_GROUP_FROM_DIGITS, ..self }
    }

    /// The same format, with a thousands separator the font can draw.
    ///
    /// A font without U+202F (Instrument Sans, Inter) gets a no-break space instead, or a plain
    /// space if it lacks that too: the SVG shaper would draw a missing U+202F as a half space,
    /// too thin to see, and never fall back to another font.
    #[must_use]
    pub fn drawn_by(self, drawable: impl Fn(char) -> bool) -> Self {
        match self.group {
            Some(NARROW_NBSP) if !drawable(NARROW_NBSP) => {
                let group = if drawable(NBSP) { NBSP } else { ' ' };
                Self { group: Some(group), ..self }
            }
            _ => self,
        }
    }

    /// Un nombre : entier sans décimales, sinon l'écriture la plus courte.
    #[must_use]
    pub fn format(&self, n: f64) -> String {
        let plain = format_number(n);
        self.localize(&plain).unwrap_or(plain)
    }

    /// Réécrit un nombre écrit sans langue (`-12345.5`, `40%`) ; `None` si
    /// `plain` n'en est pas un.
    #[must_use]
    pub fn localize(&self, plain: &str) -> Option<String> {
        let (sign, rest) = plain.strip_prefix('-').map_or((None, plain), |r| (Some(MINUS), r));
        let (number, unit) = match rest.strip_suffix(PERCENT) {
            Some(n) => (n, &rest[n.len()..]),
            None => (rest, ""),
        };
        let (int, frac) = number.split_once('.').map_or((number, None), |(i, f)| (i, Some(f)));
        let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
        if !digits(int) || frac.is_some_and(|f| !digits(f)) {
            return None;
        }
        let mut out = String::with_capacity(plain.len() + int.len() / 3 * 3);
        out.extend(sign);
        match self.group {
            Some(g) if int.len() >= self.group_from => {
                for (i, c) in int.chars().enumerate() {
                    if i > 0 && (int.len() - i) % 3 == 0 {
                        out.push(g);
                    }
                    out.push(c);
                }
            }
            _ => out.push_str(int),
        }
        if let Some(f) = frac {
            out.push(self.decimal);
            out.push_str(f);
        }
        out.push_str(unit);
        Some(out)
    }

    /// Un texte qui est un nombre, ou une étiquette « nom: nombre » dont seule
    /// la valeur est réécrite ; `None` sinon.
    fn localize_text(self, text: &str) -> Option<String> {
        if let Some(local) = self.localize_engine(text) {
            return Some(local);
        }
        let (name, value) = text.rsplit_once(NAME_VALUE)?;
        self.localize_engine(value).map(|local| format!("{name}{NAME_VALUE}{local}"))
    }

    /// A number as charts-rs writes it, with or without its `{t}` commas.
    fn localize_engine(self, text: &str) -> Option<String> {
        match ungroup_engine(text) {
            Some(plain) => self.localize(&plain),
            None => self.localize(text),
        }
    }

    /// Réécrit les textes d'un SVG qui ne sont qu'un nombre (étiquettes de
    /// valeurs, graduations, catégories numériques) ou finissent par « : nombre »
    /// (secteurs) ; le reste est inchangé, comme les textes de `keep` (saisis
    /// en texte : « 75001 » reste tel quel).
    /// Sans langue, seul le signe des négatifs change.
    #[must_use]
    pub fn localize_svg(&self, svg: &str, keep: &HashSet<String>) -> String {
        let mut out = String::with_capacity(svg.len() + svg.len() / 64);
        let mut rest = svg;
        while let Some(start) = find_text_open(rest) {
            let Some(open_end) = rest[start..].find('>').map(|i| start + i + 1) else { break };
            if rest[..open_end].ends_with("/>") {
                out.push_str(&rest[..open_end]);
                rest = &rest[open_end..];
                continue;
            }
            let Some(close) = rest[open_end..].find("</text>").map(|i| open_end + i) else { break };
            out.push_str(&rest[..open_end]);
            let content = &rest[open_end..close];
            let trimmed = content.trim();
            match self.localize_text(trimmed).filter(|_| !keep.contains(trimmed)) {
                Some(local) => {
                    let lead = content.len() - content.trim_start().len();
                    out.push_str(&content[..lead]);
                    out.push_str(&local);
                    out.push_str(&content[lead + trimmed.len()..]);
                }
                None => out.push_str(content),
            }
            rest = &rest[close..];
        }
        out.push_str(rest);
        out
    }
}

/// `text` without the commas charts-rs's `{t}` puts between thousands
/// (`-1,234,567`); `None` when it has none or they are not groups of three.
fn ungroup_engine(text: &str) -> Option<String> {
    let unsigned = text.strip_prefix('-').unwrap_or(text);
    let (first, rest) = unsigned.split_once(ENGINE_GROUP)?;
    let digits = |s: &str, n: usize| s.len() == n && s.bytes().all(|b| b.is_ascii_digit());
    let first_ok = (1..=3).contains(&first.len()) && first.bytes().all(|b| b.is_ascii_digit());
    (first_ok && rest.split(ENGINE_GROUP).all(|g| digits(g, 3))).then(|| text.replace(ENGINE_GROUP, ""))
}

/// Textes des options qui ressemblent à un nombre (catégories, noms,
/// indicateurs saisis en texte) : [`NumberFormat::localize_svg`] les laisse tels quels.
/// Les identifiants de lignes et de colonnes (`dataset.ids`, `dataset.columns`)
/// n'en sont pas : ils ne s'affichent pas.
pub(crate) fn numeric_texts(option: &ChartOption) -> HashSet<String> {
    fn visit(v: &Json, out: &mut HashSet<String>) {
        match v {
            Json::String(s) if NumberFormat::default().localize_text(s.trim()).is_some() => {
                out.insert(s.trim().to_owned());
            }
            Json::Array(items) => items.iter().for_each(|i| visit(i, out)),
            Json::Object(map) => map.values().for_each(|i| visit(i, out)),
            _ => {}
        }
    }
    let mut out = HashSet::new();
    if let Ok(mut v) = serde_json::to_value(option) {
        if let Some(dataset) = v.get_mut("dataset").and_then(Json::as_object_mut) {
            dataset.remove("ids");
            dataset.remove("columns");
        }
        visit(&v, &mut out);
    }
    out
}

/// Mark appended to a numeric category (a year) so that [`NumberFormat::localize_svg`]
/// skips it; a zero-width word joiner, removed once the numbers are written.
pub(crate) const PROTECT: &str = "\u{2060}";

/// `model` with its numeric categories marked by [`PROTECT`]: they are labels, not quantities.
pub(crate) fn protect_categories(model: &ChartModel) -> ChartModel {
    let mut model = model.clone();
    let categories = match &mut model.kind {
        ChartKind::Cartesian(c) => &mut c.categories,
        ChartKind::Waterfall(w) => &mut w.categories,
        _ => return model,
    };
    for c in categories.iter_mut().filter(|c| NumberFormat::default().localize_text(c.trim()).is_some()) {
        c.push_str(PROTECT);
    }
    model
}

/// Début de la prochaine balise `<text` (pas `<textPath`).
fn find_text_open(s: &str) -> Option<usize> {
    let mut from = 0;
    while let Some(i) = s[from..].find("<text").map(|i| from + i) {
        if matches!(s.as_bytes().get(i + 5), Some(b' ' | b'>' | b'\n' | b'\t')) {
            return Some(i);
        }
        from = i + 5;
    }
    None
}

#[cfg(test)]
#[path = "numbers_tests.rs"]
mod numbers_tests;
