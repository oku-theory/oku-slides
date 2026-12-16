//! `underfilled`: a body zone whose elements all end high up in it.

use std::collections::HashSet;

use oku_slides_core::WidgetRegistry;
use oku_slides_core::num::round_u32;

use super::scope::{Scope, sound};
use super::{Finding, FindingKind, LintThresholds, sparse};

/// Slides with a body zone and elements in it, none reaching [`LintThresholds::min_fill`].
/// Slides without a zone (title, chapter, end, toc), sparse layouts ([`sparse`]) and the
/// slides of `skip` are not checked.
pub(super) fn check(
    scope: &Scope<'_>,
    registry: &WidgetRegistry,
    thresholds: &LintThresholds,
    skip: &HashSet<&str>,
    out: &mut Vec<Finding>,
) {
    for (i, placed) in scope.slides.iter().enumerate() {
        let Some(page) = placed.page else { continue };
        if skip.contains(placed.slide.id.as_str()) || sparse(placed.slide, registry, thresholds) {
            continue;
        }
        let Some(zone) = scope.layout.zone_on(page).filter(|z| sound(z.x, z.y, z.w, z.h) && z.h > 0.0) else {
            continue;
        };
        let lowest = scope
            .layout
            .boxes_on(page)
            .iter()
            .filter(|b| sound(b.x, b.y, b.w, b.h) && scope.is_element(i, &b.id))
            .map(|b| b.y + b.h)
            .max_by(f64::total_cmp);
        let Some(lowest) = lowest else { continue };
        let fill = (lowest - zone.y) / zone.h;
        if fill < thresholds.min_fill {
            out.push(Finding {
                slide: placed.slide.id.clone(),
                element: None,
                kind: FindingKind::Underfilled { fill_pct: round_u32(fill.clamp(0.0, 1.0) * 100.0) },
            });
        }
    }
}

#[cfg(test)]
#[path = "underfilled_tests.rs"]
mod underfilled_tests;
