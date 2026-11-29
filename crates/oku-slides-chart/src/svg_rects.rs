//! The `<rect>` tags charts-rs draws, found and edited by attribute.
//!
//! charts-rs writes attributes as ` name="value"` and escapes `>` and `"` in
//! values, so a tag ends at its first `>`; a pass finds the tags it edits by
//! a marker attribute only they carry.

use std::ops::Range;

/// Byte ranges of the `<rect …>` tags of `svg` carrying the attribute `marker`.
pub(crate) fn rects(svg: &str, marker: &str) -> Vec<Range<usize>> {
    let key = format!(" {marker}=\"");
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(start) = svg[from..].find("<rect ").map(|i| i + from) {
        let end = svg[start..].find('>').map_or(svg.len(), |i| start + i + 1);
        if svg[start..end].contains(&key) {
            out.push(start..end);
        }
        from = end;
    }
    out
}

/// Value of the numeric attribute `name` of `tag`.
pub(crate) fn attr(tag: &str, name: &str) -> Option<f32> {
    let key = format!(" {name}=\"");
    let rest = &tag[tag.find(&key)? + key.len()..];
    rest[..rest.find('"')?].parse().ok()
}

/// `tag` with attribute `name` set to `value`, written as charts-rs does (one decimal).
///
/// `None` when `tag` has no such attribute or its value is unterminated.
pub(crate) fn with_attr(tag: &str, name: &str, value: f32) -> Option<String> {
    with_text(tag, name, &number(value))
}

/// `tag` with attribute `name` set to `value`, which the caller has escaped.
///
/// `None` when `tag` has no such attribute or its value is unterminated.
pub(crate) fn with_text(tag: &str, name: &str, value: &str) -> Option<String> {
    let key = format!(" {name}=\"");
    let at = tag.find(&key)? + key.len();
    let end = at + tag[at..].find('"')?;
    Some(format!("{}{value}{}", &tag[..at], &tag[end..]))
}

/// A coordinate with one decimal, `.0` dropped.
fn number(v: f32) -> String {
    let s = format!("{v:.1}");
    match s.strip_suffix(".0") {
        Some(whole) => whole.to_owned(),
        None => s,
    }
}

#[cfg(test)]
#[path = "svg_rects_tests.rs"]
mod svg_rects_tests;
