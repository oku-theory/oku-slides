//! What the fulfilment judge reads of the deck (t-2183): an outline with each slide's number, id,
//! kind and title, then each element's widget and text lines, bounded on the escaped text.
//!
//! Every string here is deck text, so data: [`flat`] removes what could fake a line or hide text
//! (line breaks, bidi and zero-width characters), then it is escaped and cut ([`safe`]).

use std::collections::HashMap;
use std::fmt::Write as _;

use oku_slides_core::{Deck, FieldOwner, WidgetRegistry};

use super::bounds::clip;
use super::deck_text::DeckText;
use super::turn_review::{LINE_CHARS, escape};

/// Longest outline the judge reads, counted in characters of the final escaped text.
pub const FULFILMENT_OUTLINE_CHARS: usize = 12_000;
/// Most slides listed by number and title once the full outline is out of room.
const LISTED_AFTER_BOUND: usize = 200;
/// Longest title of a slide listed after the bound.
const SHORT_TITLE_CHARS: usize = 60;
/// Room kept for the closing "N more slides" line.
const TAIL_CHARS: usize = 40;

/// `text` as one line free of invisible tricks: control characters and U+2028/U+2029 become one
/// space; bidi controls, zero-width characters and the byte order mark are removed.
pub(super) fn flat(text: &str) -> String {
    text.chars()
        .filter_map(|c| match c {
            c if c.is_control() || matches!(c, '\u{2028}' | '\u{2029}') => Some(' '),
            '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}' | '\u{200B}'..='\u{200D}' | '\u{2060}' | '\u{FEFF}' => {
                None
            }
            c => Some(c),
        })
        .collect()
}

/// `text` flattened ([`flat`]), escaped like the review's quotes, then cut to `max` characters
/// of that final text.
pub(super) fn safe(text: &str, max: usize) -> String {
    clip(&escape(&flat(text)), max)
}

/// The outline of `deck`, `text` being its [`DeckText`]: the deck's own fields, then the slides
/// in order, in full while [`FULFILMENT_OUTLINE_CHARS`] allow, then by number and title, then
/// counted.
pub(crate) fn fulfilment_outline(deck: &Deck, text: &DeckText, registry: &WidgetRegistry) -> String {
    let mut out = deck_line(text);
    let mut used = out.chars().count();
    let blocks: Vec<(String, String)> =
        deck.slides.iter().zip(&text.slides).enumerate().map(|(i, (s, t))| slide_block(i, s, t, registry)).collect();
    let mut shown = 0;
    for (head, body) in &blocks {
        let size = head.chars().count() + body.chars().count();
        if used + size + TAIL_CHARS > FULFILMENT_OUTLINE_CHARS {
            break;
        }
        out.push_str(head);
        out.push_str(body);
        used += size;
        shown += 1;
    }
    let mut listed = 0;
    for (i, slide) in deck.slides.iter().enumerate().skip(shown) {
        let key = format!("{}/title", slide.id);
        let title = text.slides[i].fields.iter().find(|f| f.key == key).and_then(|f| f.lines.first());
        let line = format!(
            "## {} {} {}\n",
            i + 1,
            safe(&slide.id, SHORT_TITLE_CHARS),
            safe(title.map_or("", String::as_str), SHORT_TITLE_CHARS)
        );
        let size = line.chars().count();
        if listed == LISTED_AFTER_BOUND || used + size + TAIL_CHARS > FULFILMENT_OUTLINE_CHARS {
            break;
        }
        out.push_str(&line);
        used += size;
        listed += 1;
    }
    let rest = deck.slides.len() - shown - listed;
    if rest > 0 {
        let _ = writeln!(out, "{rest} more slides");
    }
    out
}

/// `deck: title=… author=…`: the deck's own text fields that are set, as `DeckText` reads them.
fn deck_line(text: &DeckText) -> String {
    let fields: Vec<String> =
        text.deck.iter().filter_map(|f| Some(format!("{}={}", f.class, safe(f.lines.first()?, LINE_CHARS)))).collect();
    format!("deck: {}\n", fields.join("; "))
}

/// The heading of slide `i` and the lines of its elements.
fn slide_block(
    i: usize,
    slide: &oku_slides_core::Slide,
    text: &super::deck_text::SlideText,
    registry: &WidgetRegistry,
) -> (String, String) {
    // `DeckText` keeps the text fields that are not bound, in the order of `text_fields`.
    let fields: Vec<_> = slide.text_fields(registry).into_iter().filter(|tf| tf.param.bind.is_none()).collect();
    let mut title = String::new();
    let mut own = String::new();
    let mut by_element: HashMap<&str, String> = HashMap::new();
    for (tf, field) in fields.iter().zip(&text.fields) {
        for line in &field.lines {
            match tf.owner {
                FieldOwner::Slide if field.class == "title" && tf.list.is_none() => {
                    if title.is_empty() {
                        title = safe(line, LINE_CHARS);
                    }
                }
                FieldOwner::Slide => {
                    let _ = writeln!(own, "- {}: {}", safe(&tf.name(), LINE_CHARS), safe(line, LINE_CHARS));
                }
                FieldOwner::Element(e) => {
                    let _ = writeln!(
                        by_element.entry(e.id.as_str()).or_default(),
                        "- {} {}: {}",
                        safe(&e.kind, LINE_CHARS),
                        safe(&tf.name(), LINE_CHARS),
                        safe(line, LINE_CHARS)
                    );
                }
            }
        }
    }
    let mut body = own;
    for l in slide.walk() {
        let e = l.element;
        let lines = by_element.remove(e.id.as_str()).unwrap_or_default();
        if e.kind == "base/image" {
            body.push_str(&image_lines(e, &lines));
        } else if lines.is_empty() {
            let _ = writeln!(body, "- {}", safe(&e.kind, LINE_CHARS));
        } else {
            body.push_str(&lines);
        }
    }
    let head = format!("## {} {} ({}) {}\n", i + 1, safe(&slide.id, LINE_CHARS), safe(&slide.kind, LINE_CHARS), title);
    (head, body)
}

/// An image element: its illustration and its credit when set (the credit is a text field, so
/// `lines` already holds it), else `asset: (unnamed)`. Never the asset's hash.
fn image_lines(e: &oku_slides_core::Element, lines: &str) -> String {
    let illustration = e.params.text("illustration").filter(|s| !s.trim().is_empty());
    let mut out = String::new();
    if let Some(name) = illustration {
        let _ = writeln!(out, "- base/image illustration: {}", safe(name, LINE_CHARS));
    }
    out.push_str(lines);
    if out.is_empty() {
        out.push_str("- base/image asset: (unnamed)\n");
    }
    out
}

#[cfg(test)]
#[path = "fulfilment_outline_tests.rs"]
mod fulfilment_outline_tests;
