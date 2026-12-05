//! What the rules share: slides in deck order with their page, the slide each page belongs
//! to, the elements (and their parent) of each slide, the page's content area.
//!
//! Element ids are unique within a slide only: a box is read as an element of the slide
//! whose page it is on, a page belonging to the last slide marked on or before it.

use std::collections::HashMap;

use oku_slides_core::{Deck, Slide};
use serde_json::Value as Json;

use crate::Layout;

/// A slide of the deck and the page its marker is on (`None`: not rendered).
pub(super) struct Placed<'a> {
    pub slide: &'a Slide,
    pub page: Option<usize>,
    /// Each element of the slide, at any depth, and the element that holds it.
    elements: HashMap<&'a str, Option<&'a str>>,
}

/// Content area of a page, in pt from its top-left corner.
#[derive(Debug, Clone, Copy)]
pub(super) struct Area {
    pub right: f64,
    pub bottom: f64,
}

pub(super) struct Scope<'a> {
    pub layout: &'a Layout,
    pub slides: Vec<Placed<'a>>,
    /// Deck index of each slide id.
    index: HashMap<&'a str, usize>,
    /// Marker pages in ascending order, with the deck index of their slide.
    marks: Vec<(usize, usize)>,
    /// The page's content area, from the resolved tokens.
    pub page: Option<Area>,
}

impl<'a> Scope<'a> {
    pub fn new(deck: &'a Deck, layout: &'a Layout) -> Self {
        let slides: Vec<Placed<'a>> = deck
            .slides
            .iter()
            .map(|slide| Placed {
                slide,
                page: layout.page_of(&slide.id),
                elements: slide.walk().map(|l| (l.element.id.as_str(), l.owner)).collect(),
            })
            .collect();
        let index: HashMap<&str, usize> = slides.iter().enumerate().map(|(i, p)| (p.slide.id.as_str(), i)).collect();
        let mut marks: Vec<(usize, usize)> =
            layout.slides.iter().filter_map(|m| Some((m.page, *index.get(m.slide.as_str())?))).collect();
        marks.sort_unstable();
        Self { layout, slides, index, marks, page: layout.tokens.as_ref().and_then(area) }
    }

    /// Deck index of the slide `page` belongs to.
    pub fn slide_at(&self, page: usize) -> Option<usize> {
        let n = self.marks.partition_point(|&(p, _)| p <= page);
        n.checked_sub(1).map(|k| self.marks[k].1)
    }

    /// Whether `id` is an element of slide `i`.
    pub fn is_element(&self, i: usize, id: &str) -> bool {
        self.slides[i].elements.contains_key(id)
    }

    /// Whether `id` is slide `i` itself or one of its elements.
    pub fn owns(&self, i: usize, id: &str) -> bool {
        self.slides[i].slide.id == id || self.is_element(i, id)
    }

    /// Position of the slide `id` in the deck; unknown ids last.
    pub fn order(&self, id: &str) -> usize {
        self.index.get(id).copied().unwrap_or(usize::MAX)
    }

    /// Whether, in slide `i`, one of `a` and `b` holds the other at any depth.
    pub fn nested(&self, i: usize, a: &str, b: &str) -> bool {
        self.holds(i, a, b) || self.holds(i, b, a)
    }

    fn holds(&self, i: usize, outer: &str, inner: &str) -> bool {
        let elements = &self.slides[i].elements;
        let mut at = inner;
        // A deck tree has no cycle; the bound keeps a malformed one from looping.
        for _ in 0..elements.len() {
            match elements.get(at).copied().flatten() {
                Some(p) if p == outer => return true,
                Some(p) => at = p,
                None => return false,
            }
        }
        false
    }
}

/// The content area of the page from the resolved `tokens.page`.
fn area(tokens: &Json) -> Option<Area> {
    let page = tokens.get("page")?;
    let num = |k: &str| page.get(k).and_then(Json::as_f64).filter(|v| v.is_finite());
    Some(Area { right: num("width")? - num("margin-x")?, bottom: num("height")? - num("margin-bottom")? })
}

/// Whether a box is usable: finite, of non-negative size.
pub(super) fn sound(x: f64, y: f64, w: f64, h: f64) -> bool {
    [x, y, w, h].iter().all(|v| v.is_finite()) && w >= 0.0 && h >= 0.0
}
