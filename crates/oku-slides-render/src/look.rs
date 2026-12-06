//! A page's drawn content, hashed ([`page_look`]): what the reader sees, nothing else.
//!
//! `typst::utils::hash128` of a page also hashes each item's source span and introspection
//! tags, so an edit earlier in the generated source, or a token no slide reads, changes every
//! later page's hash although nothing drawn moved. This hash walks the frames and keeps only
//! positions, transforms, clips, glyphs, fonts, paints, strokes, shapes, images and links:
//! a link's URL is what a click opens, so it counts though it draws nothing.

use std::hash::{Hash, Hasher};

use typst::layout::{Frame, FrameItem};
use typst::model::Destination;
use typst_layout::Page;

/// The hash of what `page` draws: equal for two pages that look the same.
#[must_use]
pub(crate) fn page_look(page: &Page) -> u128 {
    typst::utils::hash128(&(Drawn(&page.frame), &page.fill))
}

/// A frame hashed on its drawn content only.
struct Drawn<'a>(&'a Frame);

impl Hash for Drawn<'_> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        (self.0.size(), self.0.items().len()).hash(state);
        for (at, item) in self.0.items() {
            match item {
                FrameItem::Group(group) => {
                    (0u8, at, group.transform, &group.clip).hash(state);
                    Drawn(&group.frame).hash(state);
                }
                FrameItem::Text(text) => {
                    (1u8, at, &text.font, text.size, &text.fill, &text.stroke).hash(state);
                    for g in &text.glyphs {
                        (g.id, g.x_advance, g.x_offset, g.y_advance, g.y_offset).hash(state);
                    }
                }
                FrameItem::Shape(shape, _) => {
                    (2u8, at, &shape.geometry, &shape.fill, shape.fill_rule, &shape.stroke).hash(state);
                }
                FrameItem::Image(image, size, _) => (3u8, at, image, size).hash(state),
                // An in-document target's location also moves with the generated source.
                FrameItem::Link(Destination::Url(url), size) => (4u8, at, url, size).hash(state),
                FrameItem::Link(_, size) => (5u8, at, size).hash(state),
                // Tags draw nothing.
                FrameItem::Tag(_) => {}
            }
        }
    }
}

#[cfg(test)]
#[path = "look_tests.rs"]
mod look_tests;
