//! Hex colors of chart options.

use oku_slides_i18n::Message;

use crate::error::Result;
use crate::model::inconsistent;

/// Refuses the first color that is not `#rgb` or `#rrggbb`, quoting it bounded.
pub(crate) fn check_hex<'a>(mut colors: impl Iterator<Item = &'a String>) -> Result<()> {
    match colors.find(|c| hex_color(c).is_none()) {
        Some(bad) => Err(inconsistent(Message::new("chart-bad-color").arg("color", color_echo(bad)))),
        None => Ok(()),
    }
}

/// A `#rgb` or `#rrggbb` color as lowercase `#rrggbb`, else `None`.
///
/// No trim, no alpha, ASCII hex digits only. Idempotent.
///
/// Stricter than `oku_slides_core::is_hex_color`, which also accepts an alpha channel.
pub fn hex_color(color: &str) -> Option<String> {
    let bytes = color.as_bytes();
    let [b'#', digits @ ..] = bytes else { return None };
    if !matches!(bytes.len(), 4 | 7) || !digits.iter().all(u8::is_ascii_hexdigit) {
        return None;
    }
    let mut out = String::with_capacity(7);
    out.push('#');
    for &d in digits {
        let d = char::from(d.to_ascii_lowercase());
        out.push(d);
        if digits.len() == 3 {
            out.push(d);
        }
    }
    Some(out)
}

/// Longest echo of a refused color, in chars.
const ECHO_CHARS: usize = 16;

/// A refused color as an error may quote it: its first 16 chars, `…` when cut,
/// control and bidirectional chars as `?`.
pub(crate) fn color_echo(color: &str) -> String {
    let mut out: String = color.chars().take(ECHO_CHARS).map(|c| if hidden(c) { '?' } else { c }).collect();
    if color.chars().nth(ECHO_CHARS).is_some() {
        out.push('…');
    }
    out
}

/// A control char, or one that reorders or hides text (bidi marks, embeddings, isolates).
fn hidden(c: char) -> bool {
    c.is_control()
        || matches!(c, '\u{061c}' | '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}' | '\u{feff}')
}

#[cfg(test)]
#[path = "color_tests.rs"]
mod color_tests;
