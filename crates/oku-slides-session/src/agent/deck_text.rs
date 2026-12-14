//! The text of a deck, read once to compare it before and after an agent turn: what the
//! fulfilment checks of the deck review (`gone_text`, `replaced_text`) diff.
//!
//! One [`Field`] per text param (plain or rich) of a slide, of its elements and of their list
//! items, one line per paragraph, raw (variables not filled). A field bound to a deck param
//! (`bind`) is left to the deck's own fields, which come first: the byline shows on the cover
//! through its slide, but the text is the deck's.

use oku_slides_core::{Deck, ParamType, WidgetRegistry};
use oku_slides_i18n::fold;

/// A text field: where it is and what it holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Field {
    /// Owner id and field name (`s1/title`, `b-points/body`, `b-cards/items/i1/title`): the
    /// same field before and after a turn has the same key.
    pub key: String,
    /// The kind of field: the param (or list column) name, whatever widget holds it (`title`).
    pub class: String,
    /// One line per paragraph; a plain field has one.
    pub lines: Vec<String>,
}

/// The fields of one slide, in reading order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SlideText {
    pub id: String,
    pub fields: Vec<Field>,
}

/// The text of a deck: its own params, then its slides.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct DeckText {
    pub deck: Vec<Field>,
    pub slides: Vec<SlideText>,
}

/// The named deck params that hold text a reader sees.
const DECK_FIELDS: [&str; 5] = ["title", "subtitle", "author", "date", "organization"];

impl DeckText {
    /// The text of `deck`, the widgets' params read through `registry`.
    pub(crate) fn of(deck: &Deck, registry: &WidgetRegistry) -> Self {
        let own = DECK_FIELDS.iter().filter_map(|name| {
            let text = deck.params.field(name)?;
            Some(Field { key: format!("deck/{name}"), class: (*name).to_owned(), lines: vec![text.to_owned()] })
        });
        let slides = deck
            .slides
            .iter()
            .map(|slide| SlideText {
                id: slide.id.clone(),
                fields: slide
                    .text_fields(registry)
                    .into_iter()
                    .filter(|tf| tf.param.bind.is_none())
                    .map(|tf| {
                        let name = tf.param.name.as_str();
                        let lines = match tf.param.ty {
                            ParamType::Rich => tf
                                .values
                                .rich(name)
                                .unwrap_or_default()
                                .iter()
                                .map(|p| p.runs.iter().map(|r| r.t.as_str()).collect())
                                .collect(),
                            _ => tf.values.text(name).map(str::to_owned).into_iter().collect(),
                        };
                        Field { key: format!("{}/{}", tf.owner_id, tf.name()), class: name.to_owned(), lines }
                    })
                    .collect(),
            })
            .collect();
        Self { deck: own.collect(), slides }
    }

    /// Every field, the deck's first.
    pub(crate) fn fields(&self) -> impl Iterator<Item = &Field> {
        self.deck.iter().chain(self.slides.iter().flat_map(|s| s.fields.iter()))
    }

    /// Every line of the deck, [`fold`]ed and joined by line breaks: what [`holds`] searches.
    pub(crate) fn folded(&self) -> String {
        self.fields().flat_map(|f| f.lines.iter()).map(|l| fold(l)).collect::<Vec<_>>().join("\n")
    }
}

/// Whether `hay` holds `needle` as whole words, both already [`fold`]ed: `art` is not in `party`,
/// `acme` is in `acme's` and `acme-corp`.
pub(crate) fn holds(hay: &str, needle: &str) -> bool {
    if needle.is_empty() {
        return false;
    }
    let edge = |c: Option<char>| c.is_some_and(char::is_alphanumeric);
    let (first, last) = (needle.chars().next(), needle.chars().next_back());
    hay.match_indices(needle).any(|(at, m)| {
        let before = hay[..at].chars().next_back();
        let after = hay[at + m.len()..].chars().next();
        !(edge(first) && edge(before) || edge(last) && edge(after))
    })
}

#[cfg(test)]
#[path = "deck_text_tests.rs"]
mod deck_text_tests;
