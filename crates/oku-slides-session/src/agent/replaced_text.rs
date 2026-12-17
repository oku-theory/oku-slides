//! Second fulfilment check of the deck review (t-2181): a replacement applied to some slides only.
//!
//! A *replacement* is a paragraph of a slide field (text param or list column, matched by its
//! key) that the turn changed from `A old B` to `A new B`, `A` and `B` being the words it kept at
//! each end, with both `old` and `new` non-empty. Left out, so that an edit is not mistaken for a
//! term swap: a pure insertion or deletion, a field whose paragraph count changed, a case or
//! accent change only, a span where either side holds the other (`migrate` to `migrated`), an
//! `old` of more than [`OLD_WORDS`] words or a `new` of more than [`NEW_WORDS`] (a rewrite, not a
//! term), and an `old` too short to be told from common words (under [`ONE_WORD`] letters or
//! digits for one word, [`PHRASE`] for several, unless the word is a number or a name).
//!
//! The replacement counts only where `old` is gone from the whole field. The other slides that
//! still hold `old` as whole words (any case or accent) in a field of the same kind (the param's
//! or column's name) and held it before the turn too, are the ones left behind. The deck's own
//! params are not slides: they take part in neither side. Slides are matched by id: a slide the turn
//! rebuilt under a new id has no field before, so it is neither a place where the wording was
//! replaced nor one left behind (a blind spot of the check). Deterministic, in reading order.

use std::collections::{HashMap, HashSet};

use oku_slides_i18n::{Localizer, fold};

use super::bounds::clip;
use super::deck_text::{DeckText, Field, SlideText, Words};
use super::gone_text::{is_name, is_number};

/// The most replacements one review lists; the others are counted.
pub(crate) const MAX_NOTES: usize = 4;
/// The most slides a line names on each side; the others are counted.
const MAX_SLIDES: usize = 6;
/// Longest wording a line quotes, ellipsis included.
const WORDING_CHARS: usize = 60;
/// A replaced wording longer than this many words is a rewrite.
const OLD_WORDS: usize = 6;
/// A replacing wording longer than this many words is a rewrite.
const NEW_WORDS: usize = 12;
/// Letters and digits a one-word wording needs, unless it is a number or a name.
const ONE_WORD: usize = 5;
/// Letters and digits a several-word wording needs.
const PHRASE: usize = 6;

/// A slide: its number in the deck (from 1) and id.
type Place = (usize, String);

/// A wording the turn replaced on some slides and left on others.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Stale {
    /// The old wording, as the first replaced field spelled it.
    pub old: String,
    /// What replaced it there.
    pub new: String,
    /// The slides where the old wording is gone.
    pub done: Vec<Place>,
    /// The slides that still hold it.
    pub left: Vec<Place>,
}

/// The replacements of the turn that did not reach every slide: the first [`MAX_NOTES`] and the
/// count of the others. Each side's slide text is folded and indexed once ([`Words`]): a wording
/// is looked up among the lines holding its first word, not across the whole deck.
pub(crate) fn stale(before: &DeckText, after: &DeckText) -> (Vec<Stale>, usize) {
    let (was, is) = (before.slide_words(), after.slide_words());
    // Per slide id and field key, the field's place in `after`.
    let now: HashMap<(&str, &str), (usize, usize)> = after
        .slides
        .iter()
        .enumerate()
        .flat_map(|(i, s)| s.fields.iter().enumerate().map(move |(j, f)| ((s.id.as_str(), f.key.as_str()), (i, j))))
        .collect();
    // Per folded old wording, in order of first replacement: the spelling, the new wording, the
    // classes of field it was replaced in and the slides where it was.
    let mut found: Vec<(String, Replaced)> = Vec::new();
    let mut position: HashMap<String, usize> = HashMap::new();
    for slide in &before.slides {
        for field in &slide.fields {
            let Some(&(i, j)) = now.get(&(slide.id.as_str(), field.key.as_str())) else { continue };
            for (old, new) in replacements(field, &after.slides[i].fields[j]) {
                let key = fold(&old);
                // The replacement counts only where `old` is gone from the whole field.
                if is.owners(&key).any(|at| at == (i, j)) {
                    continue;
                }
                let at = *position.entry(key.clone()).or_insert_with(|| {
                    found.push((key, Replaced { old, new, classes: HashSet::new(), done: Vec::new() }));
                    found.len() - 1
                });
                let r = &mut found[at].1;
                r.classes.insert(field.class.clone());
                if !r.done.iter().any(|(n, _)| *n == i + 1) {
                    r.done.push((i + 1, slide.id.clone()));
                }
            }
        }
    }
    let sides = Sides { before, after, was, is };
    let kept: Vec<Stale> = found.into_iter().filter_map(|(key, r)| r.left_behind(&key, &sides)).collect();
    let more = kept.len().saturating_sub(MAX_NOTES);
    (kept.into_iter().take(MAX_NOTES).collect(), more)
}

/// The deck's text before and after the turn, with their slides' lines indexed.
struct Sides<'a> {
    before: &'a DeckText,
    after: &'a DeckText,
    was: &'a Words<(usize, usize)>,
    is: &'a Words<(usize, usize)>,
}

/// One wording replaced, while the turn's slides are walked.
struct Replaced {
    old: String,
    new: String,
    classes: HashSet<String>,
    done: Vec<Place>,
}

impl Replaced {
    /// The replacement with the slides still holding its old wording; `None` when none does.
    fn left_behind(self, key: &str, sides: &Sides<'_>) -> Option<Stale> {
        let held_before: HashSet<(&str, &str)> = sides
            .was
            .owners(key)
            .map(|at| field(sides.before, at))
            .filter(|(_, f)| self.classes.contains(&f.class))
            .map(|(s, f)| (s.id.as_str(), f.key.as_str()))
            .collect();
        let mut left: Vec<Place> = sides
            .is
            .owners(key)
            .filter(|&at| {
                let (s, f) = field(sides.after, at);
                self.classes.contains(&f.class) && held_before.contains(&(s.id.as_str(), f.key.as_str()))
            })
            .map(|(i, _)| (i + 1, sides.after.slides[i].id.clone()))
            .collect();
        // Lines come in slide order: a slide's repeats are next to each other.
        left.dedup();
        (!left.is_empty()).then_some(Stale { old: self.old, new: self.new, done: self.done, left })
    }
}

/// The slide and field at `(i, j)` in `text`.
fn field(text: &DeckText, (i, j): (usize, usize)) -> (&SlideText, &Field) {
    (&text.slides[i], &text.slides[i].fields[j])
}

/// The replacements the turn made in `before`'s paragraphs, `after` being the same field now.
fn replacements(before: &Field, after: &Field) -> Vec<(String, String)> {
    if before.lines.len() != after.lines.len() {
        return Vec::new();
    }
    before
        .lines
        .iter()
        .zip(&after.lines)
        .filter(|(b, a)| b != a)
        .filter_map(|(b, a)| span(b, a))
        .filter(|(old, new)| term(old, new))
        .collect()
}

/// The words `before` has and `after` has instead, between the words they keep at each end.
fn span(before: &str, after: &str) -> Option<(String, String)> {
    let (b, a): (Vec<&str>, Vec<&str>) = (before.split_whitespace().collect(), after.split_whitespace().collect());
    let head = b.iter().zip(&a).take_while(|(x, y)| x == y).count();
    let tail = b[head..].iter().rev().zip(a[head..].iter().rev()).take_while(|(x, y)| x == y).count();
    let (old, new) = (&b[head..b.len() - tail], &a[head..a.len() - tail]);
    if old.is_empty() || new.is_empty() || old.len() > OLD_WORDS || new.len() > NEW_WORDS {
        return None;
    }
    let edge = |words: &[&str]| words.join(" ").trim_matches(|c: char| !c.is_alphanumeric()).to_owned();
    Some((edge(old), edge(new)))
}

/// Whether `old` to `new` swaps a term: different once folded, neither holding the other, and
/// `old` long enough or salient enough not to be a common word.
fn term(old: &str, new: &str) -> bool {
    let (o, n) = (fold(old), fold(new));
    if o.is_empty() || n.is_empty() || o == n || o.contains(&n) || n.contains(&o) {
        return false;
    }
    let size = o.chars().filter(|c| c.is_alphanumeric()).count();
    let single = !old.contains(char::is_whitespace);
    if single { size >= ONE_WORD || is_number(old) || is_name(old) } else { size >= PHRASE }
}

/// The review line of `s`, worded in `l`.
pub(crate) fn line(s: &Stale, l: &Localizer) -> String {
    l.tr_with(
        "review-text-stale",
        &[
            ("old", clip(&s.old, WORDING_CHARS).into()),
            ("new", clip(&s.new, WORDING_CHARS).into()),
            ("done", slides(&s.done, l).into()),
            ("left", slides(&s.left, l).into()),
        ],
    )
}

/// `places` named in `l`, the first [`MAX_SLIDES`] and the count of the others.
fn slides(places: &[Place], l: &Localizer) -> String {
    let named: Vec<String> = places
        .iter()
        .take(MAX_SLIDES)
        .map(|(number, id)| l.tr_with("lint-at-slide", &[("number", (*number).into()), ("slide", clip(id, 40).into())]))
        .collect();
    let list = named.join(", ");
    match places.len().saturating_sub(MAX_SLIDES) {
        0 => list,
        more => l.tr_with("review-list-more", &[("list", list.into()), ("more", more.into())]),
    }
}

#[cfg(test)]
#[path = "replaced_text_tests.rs"]
mod replaced_text_tests;
