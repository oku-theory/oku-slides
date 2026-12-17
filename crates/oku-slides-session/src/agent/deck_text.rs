//! The text of a deck, read once to compare it before and after an agent turn: what the
//! fulfilment checks of the deck review (`gone_text`, `replaced_text`) diff.
//!
//! One [`Field`] per text param (plain or rich) of a slide, of its elements and of their list
//! items, one line per paragraph, raw (variables not filled). A field bound to a deck param
//! (`bind`) is left to the deck's own fields, which come first: the byline shows on the cover
//! through its slide, but the text is the deck's.

use std::collections::HashMap;
use std::sync::OnceLock;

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
#[derive(Debug, Clone, Default)]
pub(crate) struct DeckText {
    pub deck: Vec<Field>,
    pub slides: Vec<SlideText>,
    /// The slides' lines, indexed on first use ([`DeckText::slide_words`]).
    index: OnceLock<Words<(usize, usize)>>,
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
        Self { deck: own.collect(), slides, index: OnceLock::new() }
    }

    /// Every field, the deck's first.
    pub(crate) fn fields(&self) -> impl Iterator<Item = &Field> {
        self.deck.iter().chain(self.slides.iter().flat_map(|s| s.fields.iter()))
    }

    /// Every line of the deck, indexed for [`Words::contains`].
    pub(crate) fn words(&self) -> Words<()> {
        Words::new(self.fields().flat_map(|f| f.lines.iter()).map(|l| ((), l.as_str())))
    }

    /// Every line of the slides (not the deck's own fields), each owned by its slide's and its
    /// field's positions in [`DeckText::slides`]. Built once per text, on first use: a text kept
    /// across the judge's input and the review is indexed once.
    pub(crate) fn slide_words(&self) -> &Words<(usize, usize)> {
        self.index.get_or_init(|| {
            Words::new(self.slides.iter().enumerate().flat_map(|(i, slide)| {
                slide
                    .fields
                    .iter()
                    .enumerate()
                    .flat_map(move |(j, f)| f.lines.iter().map(move |l| ((i, j), l.as_str())))
            }))
        })
    }
}

/// Lines [`fold`]ed once and indexed by word, each with its owner: a whole-word lookup
/// ([`holds`]) reads only the lines holding the needle's first word, not the whole text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Words<O> {
    lines: Vec<(O, String)>,
    /// Per word (a run of letters and digits), the lines holding it, in order.
    by_word: HashMap<String, Vec<usize>>,
}

impl<O: Copy> Words<O> {
    /// `lines` folded and indexed, each with its owner.
    pub(crate) fn new<'a>(lines: impl IntoIterator<Item = (O, &'a str)>) -> Self {
        let mut words = Self { lines: Vec::new(), by_word: HashMap::new() };
        for (owner, line) in lines {
            let folded = fold(line);
            let at = words.lines.len();
            for word in folded.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()) {
                let list = words.by_word.entry(word.to_owned()).or_default();
                if list.last() != Some(&at) {
                    list.push(at);
                }
            }
            words.lines.push((owner, folded));
        }
        words
    }

    /// The owners of the lines holding `needle`, already [`fold`]ed, as whole words: once per
    /// line, in line order. A needle that starts with a word only reads the lines holding that
    /// word, which a whole-word match needs; another needle reads every line.
    pub(crate) fn owners<'s>(&'s self, needle: &'s str) -> impl Iterator<Item = O> + 's {
        let first = needle.split(|c: char| !c.is_alphanumeric()).next().filter(|w| !w.is_empty());
        let candidates: Box<dyn Iterator<Item = usize> + 's> = match first {
            Some(word) => Box::new(self.by_word.get(word).into_iter().flatten().copied()),
            None => Box::new(0..self.lines.len()),
        };
        candidates.filter(|&i| holds(&self.lines[i].1, needle)).map(|i| self.lines[i].0)
    }

    /// Whether a line holds `needle`, already [`fold`]ed, as whole words.
    pub(crate) fn contains(&self, needle: &str) -> bool {
        self.owners(needle).next().is_some()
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
