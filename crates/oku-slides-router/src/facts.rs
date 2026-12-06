//! What the router knows about a turn, the hard rules that settle it without the model, and the
//! prompt the model reads.

use serde::{Deserialize, Serialize};

/// A message longer than this many characters is always complex.
pub const LONG_CHARS: usize = 1_500;

/// One agent turn, as the router sees it. The text never leaves the process.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TurnFacts {
    /// The user's message.
    pub text: String,
    /// Files attached to the message.
    pub attachments: usize,
    /// Slides in the deck, if known.
    pub slides: Option<usize>,
    /// The tab's first turn (its turn log is empty).
    pub first: bool,
    /// A Tune turn.
    pub tune: bool,
    /// The tab holds a deck.
    pub deck: bool,
}

/// A rule that sends a turn to the complex agent without running the model.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HardRule {
    /// The tab's first turn.
    First,
    /// A Tune turn.
    Tune,
    /// The message carries an attachment.
    Attachment,
    /// The message is over [`LONG_CHARS`] characters.
    Long,
    /// The tab holds no deck.
    NotDeck,
}

/// The hard rule that applies to `facts`, if any; checked in the order not-deck, first, tune,
/// attachment, long.
#[must_use]
pub fn hard_rule(facts: &TurnFacts) -> Option<HardRule> {
    if !facts.deck {
        Some(HardRule::NotDeck)
    } else if facts.first {
        Some(HardRule::First)
    } else if facts.tune {
        Some(HardRule::Tune)
    } else if facts.attachments > 0 {
        Some(HardRule::Attachment)
    } else if facts.text.chars().count() > LONG_CHARS {
        Some(HardRule::Long)
    } else {
        None
    }
}

/// The user message the model reads: `template` (`router.md`), then the turn's facts in a fixed
/// English layout, then its text. The caller wraps it in the chat template.
#[must_use]
pub fn prompt(template: &str, facts: &TurnFacts) -> String {
    let slides = facts.slides.map_or_else(|| "?".to_owned(), |n| n.to_string());
    format!("{template}Turn (slides: {slides}, attachments: {}): {}", facts.attachments, facts.text)
}

#[cfg(test)]
#[path = "facts_tests.rs"]
mod facts_tests;
