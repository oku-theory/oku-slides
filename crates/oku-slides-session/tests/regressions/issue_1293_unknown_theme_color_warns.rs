//! t-1293: a deck colored with one theme's own color (then Papier's
//! `accent-soft`, a base color since t-2163; here Pro's `brand-ink`) failed to
//! render once switched to a theme without it. It now renders, and the deck
//! warnings name the color drawn in `ink-muted` instead.

use serde_json::json;
use speculoos::prelude::*;

use crate::common::{Isolated, fixture_path, req, session, set_theme, snapshot_json};

/// The demo deck colored `brand-ink` under Pro, then moved to `theme` if another.
fn colored_under(theme: &str) -> Isolated {
    let mut s = session();
    s.open(&fixture_path()).unwrap_or_else(|e| panic!("{e:?}"));
    s.handle(set_theme("pro")).unwrap_or_else(|e| panic!("{e:?}"));
    let style = json!({"cmd": "apply", "label": "Couleur", "ops": [
        {"op": "set_style", "slide": "s-libre", "element": "e-texte", "style": {"color": "brand-ink"}}]});
    s.handle(req(style)).unwrap_or_else(|e| panic!("{e:?}"));
    if theme != "pro" {
        s.handle(set_theme(theme)).unwrap_or_else(|e| panic!("{e:?}"));
    }
    s
}

/// The deck warnings naming `brand-ink`.
fn brand_ink_warnings(s: &mut Isolated) -> Vec<String> {
    let warnings = snapshot_json(s)["warnings"].as_array().cloned().unwrap_or_default();
    warnings.iter().filter_map(|w| w["text"].as_str()).filter(|w| w.contains("brand-ink")).map(str::to_owned).collect()
}

#[test]
fn snapshot_under_theme_without_the_color_warns_once() {
    let mut s = colored_under("papier");
    assert_that!(brand_ink_warnings(&mut s)).has_length(1);
}

#[test]
fn snapshot_under_theme_with_the_color_does_not_warn() {
    let mut s = colored_under("pro");
    assert_that!(brand_ink_warnings(&mut s)).is_empty();
}
