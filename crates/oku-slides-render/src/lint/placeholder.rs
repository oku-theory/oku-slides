//! `placeholder`: bracketed text left for someone to fill, like `[To be specified]`.

use oku_slides_core::params::{ParamValue, Params};
use oku_slides_core::{Deck, Slide};

use super::{Finding, FindingKind, LintThresholds};

/// The first placeholder of each text parameter of every slide and element of `filled` (the
/// deck with its read lists filled in), list items included, bound ones as the render read
/// them. Key-figure values are validated elsewhere (t-1972).
pub(super) fn check(filled: &Deck, thresholds: &LintThresholds, out: &mut Vec<Finding>) {
    for slide in &filled.slides {
        scan(slide, None, &slide.params, thresholds, out);
        for l in slide.walk() {
            scan(slide, Some(&l.element.id), &l.element.params, thresholds, out);
        }
    }
}

fn scan(slide: &Slide, element: Option<&str>, params: &Params, thresholds: &LintThresholds, out: &mut Vec<Finding>) {
    for (name, value) in params.iter() {
        if let Some(text) = in_value(value) {
            out.push(Finding {
                slide: slide.id.clone(),
                element: element.map(str::to_owned),
                kind: FindingKind::Placeholder { field: name.to_owned(), text: cut(&text, thresholds.max_quote_chars) },
            });
        }
    }
}

/// The first placeholder of a text value: plain, rich (runs joined per paragraph) or the
/// columns of list items. Slots are walked as elements.
fn in_value(value: &ParamValue) -> Option<String> {
    match value {
        ParamValue::Text(s) => find(s).map(str::to_owned),
        ParamValue::Rich(paragraphs) => paragraphs.iter().find_map(|p| {
            let text: String = p.runs.iter().map(|r| r.t.as_str()).collect();
            find(&text).map(str::to_owned)
        }),
        ParamValue::List(items) => items.iter().flat_map(|it| it.values.iter()).find_map(|(_, v)| in_value(v)),
        ParamValue::Slot(_) | ParamValue::Value(_) => None,
    }
}

/// The first bracketed placeholder of `s`: `[…]` holding words, not a Markdown link
/// (`[text](url)`, `[text][ref]`), a footnote (`[^1]`), an index right after a word
/// (`a[i]`), a reference number (`[1]`, `[2, 3]`), a checkbox (`[ ]`, `[x]`) or an elision
/// mark (`[…]`, `[...]`). Bracketed words such as `[Smith 2020]` still count.
pub(super) fn find(s: &str) -> Option<&str> {
    let mut open = None;
    for (i, c) in s.char_indices() {
        match c {
            '[' => open = Some(i),
            ']' => {
                if let Some(o) = open.take() {
                    // `[` and `]` are one byte: both slices start on a character boundary.
                    let linked = s[i + 1..].starts_with(['(', '[']) || s[..o].ends_with(']');
                    let indexed = s[..o].chars().next_back().is_some_and(|c| c.is_alphanumeric() || c == '_');
                    if !linked && !indexed && holds_words(&s[o + 1..i]) {
                        return Some(&s[o..=i]);
                    }
                }
            }
            _ => {}
        }
    }
    None
}

fn holds_words(inner: &str) -> bool {
    let t = inner.trim();
    let reference = t.chars().all(|c| c.is_ascii_digit() || matches!(c, ',' | '-' | ' '));
    let elision = t.chars().all(|c| matches!(c, '.' | '…'));
    !reference && !elision && !t.starts_with('^') && !t.eq_ignore_ascii_case("x")
}

/// `text` cut to `max` characters, an ellipsis marking the cut.
fn cut(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        return text.to_owned();
    }
    let mut out: String = text.chars().take(max.saturating_sub(1)).collect();
    out.push('…');
    out
}

#[cfg(test)]
#[path = "placeholder_tests.rs"]
mod placeholder_tests;
