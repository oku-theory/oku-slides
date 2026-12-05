//! Key figures set by an op: a new or changed figure value must carry a number.
//!
//! [`Figures`] holds the value of every `plain(figure: true)` param of a slide and its
//! elements before the op; `refs::Guard` checks, after it, each figure value that is absent
//! from it or differs (`is_figure`). An unchanged value is never checked again: a deck stored
//! before the rule must not block an unrelated edit.

use std::collections::BTreeMap;

use crate::error::OpError;
use crate::figure::is_figure;
use crate::model::Slide;
use crate::params::{ParamValue, Params};
use crate::widget::WidgetRegistry;

/// Figure values by (owner id, param): the slide id owns the slide's params.
#[derive(Default)]
pub(super) struct Figures(BTreeMap<(String, String), String>);

impl Figures {
    /// The figure values of `slide` and its elements.
    pub(super) fn take(registry: &WidgetRegistry, slide: &Slide) -> Figures {
        let mut out = BTreeMap::new();
        push(&mut out, registry, &slide.kind, &slide.id, &slide.params);
        for located in slide.walk() {
            let e = located.element;
            push(&mut out, registry, &e.kind, &e.id, &e.params);
        }
        Figures(out)
    }

    /// Refuses the first figure value of `slide` new since `self` that is not a number.
    pub(super) fn check(&self, registry: &WidgetRegistry, slide: &Slide) -> Result<(), OpError> {
        let after = Figures::take(registry, slide);
        for (key, value) in after.0 {
            if self.0.get(&key) != Some(&value) && !is_figure(&value) {
                return Err(OpError::not_a_figure(&key.0, &value));
            }
        }
        Ok(())
    }
}

fn push(
    out: &mut BTreeMap<(String, String), String>,
    registry: &WidgetRegistry,
    kind: &str,
    owner: &str,
    params: &Params,
) {
    let Some(schema) = registry.get(kind) else { return };
    for p in schema.params.iter().filter(|p| p.figure) {
        if let Some(ParamValue::Text(v)) = params.get(&p.name) {
            out.insert((owner.to_owned(), p.name.clone()), v.clone());
        }
    }
}

#[cfg(test)]
#[path = "figure_check_tests.rs"]
mod figure_check_tests;
