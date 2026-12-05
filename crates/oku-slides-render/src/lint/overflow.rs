//! `overflow`: a box past its limit, or a slide that runs onto another page.

use std::collections::HashSet;

use oku_slides_core::num::round_u32;

use super::scope::{Area, Scope, sound};
use super::{Finding, FindingKind, LintThresholds, OverflowSide};

/// A box to check: its slide, its owner, and its edges in pt from the page's top-left.
struct Edges<'a> {
    slide: usize,
    owner: &'a str,
    page: usize,
    right: f64,
    bottom: f64,
}

/// Element boxes and non-empty text fields past their limit: on a page after their slide's,
/// below or right of the body zone (elements) or of the page's content area (the slide's
/// own fields), or below their own frame. One finding per slide or element, the first
/// limit it passes; a slide running onto another page is one finding, naming its first box
/// there.
pub(super) fn check(scope: &Scope<'_>, thresholds: &LintThresholds, out: &mut Vec<Finding>) {
    let layout = scope.layout;
    let mut seen = HashSet::new();
    let mut paged = HashSet::new();
    let mut report = |e: &Edges<'_>, side: OverflowSide, by: f64| {
        let element = scope.is_element(e.slide, e.owner).then(|| e.owner.to_owned());
        let first = if side == OverflowSide::Page { paged.insert(e.slide) } else { true };
        if first && seen.insert((e.slide, element.clone())) {
            out.push(Finding {
                slide: scope.slides[e.slide].slide.id.clone(),
                element,
                kind: FindingKind::Overflow { side, pt: round_u32(by.max(0.0)) },
            });
        }
    };
    for b in layout.boxes.iter().filter(|b| sound(b.x, b.y, b.w, b.h)) {
        let Some(slide) = scope.slide_at(b.page).filter(|&i| scope.is_element(i, &b.id)) else { continue };
        let e = Edges { slide, owner: &b.id, page: b.page, right: b.x + b.w, bottom: b.y + b.h };
        if let Some((side, by)) = past(scope, &e, thresholds) {
            report(&e, side, by);
        }
    }
    for f in layout.fields.iter().filter(|f| !f.empty && sound(f.x, f.y, f.w, f.h)) {
        let Some(slide) = scope.slide_at(f.page).filter(|&i| scope.owns(i, &f.owner)) else { continue };
        let e = Edges { slide, owner: &f.owner, page: f.page, right: f.x + f.w, bottom: f.y + f.h };
        if let Some((side, by)) = past(scope, &e, thresholds).or_else(|| below_frame(scope, &e, thresholds)) {
            report(&e, side, by);
        }
    }
}

/// The first limit of its slide that `e` passes, and by how much.
fn past(scope: &Scope<'_>, e: &Edges<'_>, thresholds: &LintThresholds) -> Option<(OverflowSide, f64)> {
    let page = scope.slides[e.slide].page?;
    if e.page != page {
        return Some((OverflowSide::Page, 0.0));
    }
    let zone = scope
        .is_element(e.slide, e.owner)
        .then(|| scope.layout.zone_on(page))
        .flatten()
        .filter(|z| sound(z.x, z.y, z.w, z.h));
    let limit = zone.map(|z| Area { right: z.x + z.w, bottom: z.y + z.h }).or(scope.page)?;
    let below = e.bottom - limit.bottom;
    let right = e.right - limit.right;
    if below > thresholds.tolerance_pt {
        Some((OverflowSide::Bottom, below))
    } else if right > thresholds.tolerance_pt {
        Some((OverflowSide::Right, right))
    } else {
        None
    }
}

/// How far an element's text field ends below the element's own box.
fn below_frame(scope: &Scope<'_>, e: &Edges<'_>, thresholds: &LintThresholds) -> Option<(OverflowSide, f64)> {
    let own = scope.layout.boxes_on(e.page).iter().find(|b| b.id == e.owner && sound(b.x, b.y, b.w, b.h))?;
    let by = e.bottom - (own.y + own.h);
    (by > thresholds.tolerance_pt).then_some((OverflowSide::Bottom, by))
}

#[cfg(test)]
#[path = "overflow_tests.rs"]
mod overflow_tests;
