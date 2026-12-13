//! `empty_body`: a content slide whose body shows nothing but, at most, heading lines.

use std::collections::HashSet;

use oku_slides_core::kinds::{base, essentiel};
use oku_slides_core::params::{ParamValue, Params};
use oku_slides_core::{Deck, ListBinding, ResolvedList, ResolvedLists, Slide};

use super::{Finding, FindingKind, LintThresholds};

/// What one element of a body shows.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Shows {
    /// Something a reader takes in: text, a picture, a chart, items.
    Content,
    /// Only heading lines: a title with nothing under it.
    Headings,
    /// Nothing: no text, or a list with no item.
    Nothing,
}

/// Every `essentiel/content` slide of `filled` (the deck with its read lists filled in) whose
/// elements show no content, a body with no element at all included. Cover, title, contents,
/// chapter, end and blank slides are other layouts and not checked; a slide with a picture, a
/// chart or any other widget has content. Heading-only text is let through in the sparse
/// layouts ([`LintThresholds::sparse_layouts`]), which center a single statement on purpose.
pub(super) fn check(filled: &Deck, lists: &ResolvedLists, thresholds: &LintThresholds, out: &mut Vec<Finding>) {
    for slide in filled.slides.iter().filter(|s| s.kind == essentiel::CONTENT) {
        let shown = shown(slide, lists);
        let heading_only = match shown {
            Shows::Content => continue,
            Shows::Headings => true,
            Shows::Nothing => false,
        };
        let sparse = slide.params.text("layout").is_some_and(|l| thresholds.sparse_layouts.contains(&l));
        if !(heading_only && sparse) {
            out.push(Finding { slide: slide.id.clone(), element: None, kind: FindingKind::EmptyBody { heading_only } });
        }
    }
}

/// The best of what the leaf elements of `slide` show: a container is judged by its children.
fn shown(slide: &Slide, lists: &ResolvedLists) -> Shows {
    let parents: HashSet<&str> = slide.walk().filter_map(|l| l.owner).collect();
    slide
        .walk()
        .filter(|l| !parents.contains(l.element.id.as_str()))
        .map(|l| {
            let emptied = emptied_list(lists, &slide.id, &l.element.id);
            element(&l.element.kind, &l.element.params, emptied)
        })
        .fold(Shows::Nothing, |best, s| match (best, s) {
            (Shows::Content, _) | (_, Shows::Content) => Shows::Content,
            (Shows::Headings, _) | (_, Shows::Headings) => Shows::Headings,
            _ => Shows::Nothing,
        })
}

/// Whether a bound list of the element resolved to no item.
fn emptied_list(lists: &ResolvedLists, slide: &str, element: &str) -> bool {
    lists
        .iter()
        .any(|(k, l)| k.slide == slide && k.element == element && matches!(l, ResolvedList::Items(i) if i.is_empty()))
}

/// What a leaf element shows. `emptied`: one of its bound lists has no item. Text is read from
/// any param of a `base/text` (its body); another widget shows content unless every list it
/// holds is a bound one that came out empty, with no other list, binding or child left.
fn element(kind: &str, params: &Params, emptied: bool) -> Shows {
    if kind == base::TEXT {
        return text(params);
    }
    let holds = params.iter().any(|(_, v)| match v {
        ParamValue::List(_) | ParamValue::Slot(_) => true,
        ParamValue::Value(v) => ListBinding::from_value(v).is_some(),
        _ => false,
    });
    if emptied && !holds { Shows::Nothing } else { Shows::Content }
}

/// What the text params of a `base/text` show: heading lines only, or nothing, or a body.
fn text(params: &Params) -> Shows {
    let mut shows = Shows::Nothing;
    for (_, value) in params.iter() {
        match value {
            ParamValue::Text(s) if !s.trim().is_empty() => return Shows::Content,
            ParamValue::Rich(paragraphs) => {
                for p in paragraphs {
                    if p.runs.iter().all(|r| r.t.trim().is_empty()) {
                        continue;
                    }
                    if p.heading.is_none() {
                        return Shows::Content;
                    }
                    shows = Shows::Headings;
                }
            }
            _ => {}
        }
    }
    shows
}

#[cfg(test)]
#[path = "empty_body_tests.rs"]
mod empty_body_tests;
