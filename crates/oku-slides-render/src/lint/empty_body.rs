//! `empty_body`: a content slide whose body shows nothing but, at most, heading lines.

use std::collections::HashSet;

use oku_slides_core::params::{ParamValue, Params};
use oku_slides_core::{Deck, ListBinding, ParamType, Slide, SlotMode, WidgetRegistry, WidgetSchema};

use super::{Finding, FindingKind, LintThresholds, sparse};

/// What one element of a body shows, from least to most.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Shows {
    /// Nothing: no text, no item, no child.
    Nothing,
    /// Only heading lines: a title with nothing under it.
    Headings,
    /// Something a reader takes in: text, a picture, a chart, items.
    Content,
}

/// Every content slide of `filled` (the deck with its read lists filled in) whose elements show
/// no content, a body with no element at all included. A content slide is one whose layout
/// declares a laid-out (flow) slot: cover, contents, chapter, end and blank slides declare none
/// and are not checked, nor is a slide of an unknown layout. Heading-only text is let through in
/// a sparse layout ([`sparse`]), which centers a single statement on purpose.
pub(super) fn check(filled: &Deck, registry: &WidgetRegistry, thresholds: &LintThresholds) -> Vec<Finding> {
    filled
        .slides
        .iter()
        .filter(|s| registry.get(&s.kind).is_some_and(lays_out))
        .filter_map(|slide| {
            let heading_only = match shown(slide, registry) {
                Shows::Content => return None,
                Shows::Headings => true,
                Shows::Nothing => false,
            };
            (!(heading_only && sparse(slide, registry, thresholds))).then(|| Finding {
                slide: slide.id.clone(),
                element: None,
                kind: FindingKind::EmptyBody { heading_only },
            })
        })
        .collect()
}

/// Whether the layout `schema` declares a laid-out body: a flow slot.
fn lays_out(schema: &WidgetSchema) -> bool {
    schema.params.iter().any(|p| matches!(p.ty, ParamType::Slot { mode: SlotMode::Flow, .. }))
}

/// The best of what the leaf elements of `slide` show: a container is judged by its children.
fn shown(slide: &Slide, registry: &WidgetRegistry) -> Shows {
    let parents: HashSet<&str> = slide.walk().filter_map(|l| l.owner).collect();
    slide
        .walk()
        .filter(|l| !parents.contains(l.element.id.as_str()))
        .map(|l| element(&l.element.kind, &l.element.params, registry))
        .max()
        .unwrap_or(Shows::Nothing)
}

/// The icon widget: it always draws the glyph its `name` choice picks (`star` by default), label
/// or not. No schema trait tells a glyph choice from a tone or color one, so it is named.
const ICON: &str = "base/icon";

/// What an element shows, read through the params its widget declares. A widget that draws a
/// picture, a chart or a table (an asset or a host param) shows content, even with no asset set
/// (Typst draws a placeholder); so does an icon ([`ICON`]), and one with no text, list or slot
/// to read, or an unknown one. Any other shows its best text or list, a plain text counting as
/// body text (never as a heading); its slots are judged through its children.
fn element(kind: &str, params: &Params, registry: &WidgetRegistry) -> Shows {
    if kind == ICON {
        return Shows::Content;
    }
    let Some(schema) = registry.get(kind) else { return Shows::Content };
    let mut read = None;
    for p in &schema.params {
        let shows = match p.ty {
            ParamType::Asset | ParamType::Host { .. } => return Shows::Content,
            ParamType::Plain | ParamType::Rich => text(params.get(&p.name)),
            ParamType::List { .. } => list(params.get(&p.name)),
            ParamType::Slot { .. } => Shows::Nothing,
            ParamType::Flag | ParamType::Number { .. } | ParamType::Choice { .. } | ParamType::Grid => continue,
        };
        read = read.max(Some(shows));
    }
    read.unwrap_or(Shows::Content)
}

/// What a text param shows: heading lines only, or nothing, or a body.
fn text(value: Option<&ParamValue>) -> Shows {
    match value {
        Some(ParamValue::Text(s)) if !s.trim().is_empty() => Shows::Content,
        Some(ParamValue::Rich(paragraphs)) => paragraphs
            .iter()
            .filter(|p| !p.runs.iter().all(|r| r.t.trim().is_empty()))
            .map(|p| if p.heading.is_none() { Shows::Content } else { Shows::Headings })
            .max()
            .unwrap_or(Shows::Nothing),
        _ => Shows::Nothing,
    }
}

/// What a list param shows: items, or a bound list still pending (read lists are filled in,
/// an empty one dropped), or nothing.
fn list(value: Option<&ParamValue>) -> Shows {
    match value {
        Some(ParamValue::List(items)) if !items.is_empty() => Shows::Content,
        Some(ParamValue::Value(v)) if ListBinding::from_value(v).is_some() => Shows::Content,
        _ => Shows::Nothing,
    }
}

#[cfg(test)]
#[path = "empty_body_tests.rs"]
mod empty_body_tests;
