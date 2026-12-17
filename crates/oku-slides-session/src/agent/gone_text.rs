//! First fulfilment check of the deck review (t-2180): text a turn removed without being asked.
//!
//! The salient tokens of the deck's text at turn start (names, dates, numbers) that the deck no
//! longer holds anywhere at the end, and that the request does not mention. The text of a slide
//! the turn removed (deleted, or merged away: its id is gone) is left out: it left with the slide,
//! by the turn's decision; a token a kept slide lost still counts (t-2195). Blind spot: a slide the
//! turn rebuilt under a new id (delete and add) counts as removed, so the text it dropped goes
//! unseen; only a slide that keeps its id is compared. Deterministic: the
//! same two texts and request give the same tokens, in reading order.
//!
//! A token is salient when it is a number (two characters or more, one a digit: `2026`, `12`,
//! `Q3`) or a capitalized word (two letters or more) that is not the first word of a sentence,
//! is on a line of at most [`LABEL_WORDS`] words (a byline, a label, a short title), or has
//! a name shape: mixed cases (`McKinsey`), or an all-caps acronym of at most [`ACRONYM_LETTERS`]
//! letters on a line with lowercase letters (`SNCF`). A plain capitalized word opening a sentence,
//! and an all-caps one of more letters (`IMPORTANT`), are not told from a common word: the check is
//! language-blind, without word lists. A short all-caps lead (`NOTE`) still passes as an acronym.
//! Scripts without capitals only count through their numbers. A word is matched as a whole word,
//! ignoring case and accents; a token the request spells (or the deck still holds, wherever) is
//! no loss.

use std::collections::HashSet;

use oku_slides_i18n::{Localizer, fold};

use super::bounds::clip;
use super::deck_text::{DeckText, Words};

/// The most tokens one review line lists; the others are counted.
pub(crate) const MAX_TOKENS: usize = 8;
/// Longest token the line shows, ellipsis included.
const TOKEN_CHARS: usize = 40;
/// A line of at most this many words is a label or a name: its first word counts too.
const LABEL_WORDS: usize = 4;
/// An all-caps word of at most this many letters, opening a sentence, may be an acronym.
const ACRONYM_LETTERS: usize = 5;

/// What a turn took out of the deck, unasked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Gone {
    /// The first [`MAX_TOKENS`] tokens, in the deck's reading order.
    pub tokens: Vec<String>,
    /// The tokens past those.
    pub more: usize,
}

/// The tokens of `before` that `after` no longer holds and `request` does not name, the slides
/// `after` no longer has left out; `None` when there are none.
pub(crate) fn gone(before: &DeckText, after: &DeckText, request: &str) -> Option<Gone> {
    let (kept, asked) = (after.words(), Words::new([((), request)]));
    let staying: HashSet<&str> = after.slides.iter().map(|s| s.id.as_str()).collect();
    let fields = before
        .deck
        .iter()
        .chain(before.slides.iter().filter(|s| staying.contains(s.id.as_str())).flat_map(|s| &s.fields));
    let mut lost: Vec<String> = salient(fields.flat_map(|f| f.lines.iter()))
        .into_iter()
        .filter(|t| {
            let t = fold(t);
            !kept.contains(&t) && !asked.contains(&t)
        })
        .collect();
    if lost.is_empty() {
        return None;
    }
    let more = lost.len().saturating_sub(MAX_TOKENS);
    lost.truncate(MAX_TOKENS);
    Some(Gone { tokens: lost, more })
}

/// The review line for `gone`, worded in `l`.
pub(crate) fn line(gone: &Gone, l: &Localizer) -> String {
    let tokens: Vec<String> = gone.tokens.iter().map(|t| format!("“{}”", clip(t, TOKEN_CHARS))).collect();
    let tokens = tokens.join(", ");
    if gone.more == 0 {
        l.tr_with("review-text-gone", &[("tokens", tokens.into())])
    } else {
        l.tr_with("review-text-gone-more", &[("tokens", tokens.into()), ("more", gone.more.into())])
    }
}

/// The salient tokens of `lines`, each once (by [`fold`]), in reading order.
fn salient<'a>(lines: impl Iterator<Item = &'a String>) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for line in lines {
        for token in tokens_of(line) {
            if seen.insert(fold(&token)) {
                out.push(token);
            }
        }
    }
    out
}

/// The salient tokens of one line.
fn tokens_of(line: &str) -> Vec<String> {
    let words: Vec<&str> = line.split_whitespace().collect();
    let label = words.len() <= LABEL_WORDS;
    let lower = line.chars().any(char::is_lowercase);
    let mut sentence_start = true;
    let mut out = Vec::new();
    for word in words {
        let starts = std::mem::replace(&mut sentence_start, word.ends_with(['.', '!', '?', '…']));
        let token = bare(word);
        if is_number(token) || (is_name(token) && (label || !starts || name_shaped(token, lower))) {
            out.push(token.to_owned());
        }
    }
    out
}

/// `word` without the punctuation around it and a trailing possessive.
fn bare(word: &str) -> &str {
    let word = word.trim_matches(|c: char| !c.is_alphanumeric());
    word.strip_suffix("'s").or_else(|| word.strip_suffix("’s")).unwrap_or(word)
}

/// Two characters or more, one of them a digit or another number.
pub(super) fn is_number(token: &str) -> bool {
    token.chars().count() >= 2 && token.chars().any(char::is_numeric)
}

/// A capital, then at least one more letter.
pub(super) fn is_name(token: &str) -> bool {
    token.chars().next().is_some_and(char::is_uppercase) && token.chars().filter(|c| c.is_alphabetic()).count() >= 2
}

/// A name or an acronym, whatever its place in a sentence: it mixes cases (`McKinsey`), or it is
/// all capitals of at most [`ACRONYM_LETTERS`] letters (`SNCF`) on a line that has lowercase
/// letters (`lower`). A longer all-caps word (`IMPORTANT`), or one among capitals only, is a
/// style, not a name. A short one (`NOTE`) is not told from an acronym.
fn name_shaped(token: &str, lower: bool) -> bool {
    let inner_capital = token.chars().skip(1).any(char::is_uppercase);
    if token.chars().any(char::is_lowercase) {
        return inner_capital;
    }
    inner_capital && lower && token.chars().filter(|c| c.is_alphabetic()).count() <= ACRONYM_LETTERS
}

#[cfg(test)]
#[path = "gone_text_tests.rs"]
mod gone_text_tests;
