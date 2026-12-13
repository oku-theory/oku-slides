//! Theme color names a widget source names that not every theme defines.
//!
//! Pack code resolves a color name strictly (`color-of` panics on an unknown
//! name), so a widget naming a color only one theme defines breaks the deck
//! as soon as another theme renders it (t-2163). The base colors are those of
//! `default-tokens.json`, which every theme inherits. Only literal names in a
//! `color-of(…, "name")` call are seen; a computed name is not checked.

use std::collections::BTreeSet;

use crate::theme_schema::default_tokens;

/// The base color names, which every theme defines, sorted.
pub(crate) fn base_colors() -> Vec<String> {
    default_tokens()
        .get("color")
        .and_then(|c| c.as_object())
        .map(|c| c.keys().cloned().collect::<BTreeSet<_>>().into_iter().collect())
        .unwrap_or_default()
}

/// The names `source` passes as a literal to `color-of`, hex values and longer identifiers aside.
pub(crate) fn named_colors(source: &str) -> BTreeSet<&str> {
    const CALL: &str = "color-of(";
    let mut names = BTreeSet::new();
    let mut rest = source;
    while let Some(at) = rest.find(CALL) {
        let call = !rest[..at].ends_with(|c: char| c.is_alphanumeric() || c == '-' || c == '_');
        rest = &rest[at + CALL.len()..];
        if let Some(name) = call.then(|| second_literal(rest)).flatten().filter(|n| !n.starts_with('#')) {
            names.insert(name);
        }
    }
    names
}

/// The string literal the call's second argument is, read from just after its `(`.
fn second_literal(args: &str) -> Option<&str> {
    let mut depth = 0usize;
    let mut quoted = false;
    let mut comma = None;
    for (i, c) in args.char_indices() {
        match c {
            '"' if depth == 0 => return None,
            '"' => quoted = !quoted,
            _ if quoted => {}
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' if depth == 0 => return None,
            ')' | ']' | '}' => depth -= 1,
            ',' if depth == 0 => {
                comma = Some(i);
                break;
            }
            _ => {}
        }
    }
    let after = args[comma? + 1..].trim_start().strip_prefix('"')?;
    let end = after.find(['"', '\n'])?;
    after[end..].starts_with('"').then(|| &after[..end])
}

/// The names `source` gives `color-of` that are not base colors nor named in `previous`, sorted.
///
/// `previous` is the widget's source before the write: a name it already used
/// is kept, so an imported or older widget can still be edited.
pub(crate) fn foreign_colors(source: &str, previous: Option<&str>, base: &[String]) -> Vec<String> {
    let kept = previous.map(named_colors).unwrap_or_default();
    named_colors(source)
        .into_iter()
        .filter(|n| !base.iter().any(|b| b == n) && !kept.contains(n))
        .map(str::to_owned)
        .collect()
}

#[cfg(test)]
#[path = "widget_colors_tests.rs"]
mod widget_colors_tests;
