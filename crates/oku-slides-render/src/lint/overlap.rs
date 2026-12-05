//! `overlap`: two texts of a slide drawn over each other.

use std::collections::BTreeMap;

use oku_slides_core::num::round_u32;

use super::scope::{Scope, sound};
use super::{Finding, FindingKind, LintThresholds};
use crate::FieldBox;

/// Pairs of non-empty text fields of a slide's page, of different owners neither nested in
/// the other, sharing more than [`LintThresholds::max_overlap`] of the smaller one. Shapes,
/// images and charts may sit behind text on purpose: only texts are compared. One finding
/// per pair of owners, the largest share.
pub(super) fn check(scope: &Scope<'_>, thresholds: &LintThresholds, out: &mut Vec<Finding>) {
    let layout = scope.layout;
    let mut found: BTreeMap<(usize, Option<String>, String), u32> = BTreeMap::new();
    for (i, placed) in scope.slides.iter().enumerate() {
        let Some(page) = placed.page else { continue };
        let mut texts: Vec<&FieldBox> = layout
            .fields_on(page)
            .iter()
            .filter(|f| !f.empty && sound(f.x, f.y, f.w, f.h) && f.w > 0.0 && f.h > 0.0 && scope.owns(i, &f.owner))
            .collect();
        if texts.len() > thresholds.max_texts_per_page {
            tracing::warn!(
                page,
                texts = texts.len(),
                kept = thresholds.max_texts_per_page,
                "slide lint overlap texts cut"
            );
            texts.truncate(thresholds.max_texts_per_page);
        }
        for (n, a) in texts.iter().enumerate() {
            for b in &texts[n + 1..] {
                if a.owner == b.owner || scope.nested(i, &a.owner, &b.owner) {
                    continue;
                }
                let share = shared(a, b);
                if share <= thresholds.max_overlap {
                    continue;
                }
                // The element is named first, the slide's own field second.
                let (first, second) = if scope.is_element(i, &a.owner) { (a, b) } else { (b, a) };
                let element = scope.is_element(i, &first.owner).then(|| first.owner.clone());
                let with = if scope.is_element(i, &second.owner) { second.owner.clone() } else { second.field.clone() };
                let pct = round_u32(share.min(1.0) * 100.0);
                let at = found.entry((i, element, with)).or_insert(pct);
                *at = (*at).max(pct);
            }
        }
    }
    out.extend(found.into_iter().map(|((i, element, with), pct)| Finding {
        slide: scope.slides[i].slide.id.clone(),
        element,
        kind: FindingKind::Overlap { with, pct },
    }));
}

/// Share of the smaller of `a` and `b` that the other covers (0 to 1).
fn shared(a: &FieldBox, b: &FieldBox) -> f64 {
    let w = (a.x + a.w).min(b.x + b.w) - a.x.max(b.x);
    let h = (a.y + a.h).min(b.y + b.h) - a.y.max(b.y);
    if w <= 0.0 || h <= 0.0 {
        return 0.0;
    }
    w * h / (a.w * a.h).min(b.w * b.h)
}

#[cfg(test)]
#[path = "overlap_tests.rs"]
mod overlap_tests;
