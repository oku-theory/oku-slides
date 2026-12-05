//! The slide lint of the installed deck render ([`oku_slides_render::lint`], run by the render
//! worker): what a change brought ([`Session::lint_since`]), worded for the agent ([`lines`]),
//! counted per rule for replay ([`counts`]).

use std::collections::{BTreeMap, HashMap, HashSet};
use std::hash::BuildHasher;

use oku_slides_core::{Deck, Slide};
use oku_slides_i18n::Localizer;
use oku_slides_render_worker::RemoteCompiled;

pub use oku_slides_render::{Finding, FindingKind, LintThresholds, OverflowSide};

use crate::Session;
use crate::agent::bounds::label;

/// The state a change is compared with ([`Session::lint_mark`]): findings and slides before it.
#[derive(Debug, Clone, Default)]
pub struct LintMark {
    /// `None` when the deck was not rendered yet: nothing is known to be old.
    findings: Option<Vec<Finding>>,
    slides: HashMap<String, Slide>,
}

impl Session {
    /// The findings of the installed deck render, in deck order; `None` before any render.
    #[must_use]
    pub fn lint(&self) -> Option<&[Finding]> {
        self.compiled.as_ref().map(RemoteCompiled::lint)
    }

    /// The findings and slides now, for [`Session::lint_since`] after a change.
    #[must_use]
    pub fn lint_mark(&self) -> LintMark {
        LintMark {
            findings: self.lint().map(<[Finding]>::to_vec),
            slides: self.deck().slides.iter().map(|s| (s.id.clone(), s.clone())).collect(),
        }
    }

    /// The findings a change since `mark` brought or left in place: see [`fresh`]. A mark taken
    /// before any render knows no old finding: only those on touched slides are the change's.
    #[must_use]
    pub fn lint_since(&self, mark: &LintMark) -> Vec<Finding> {
        let after = self.lint().unwrap_or_default();
        let touched: HashSet<&str> =
            self.deck().slides.iter().filter(|s| mark.slides.get(&s.id) != Some(*s)).map(|s| s.id.as_str()).collect();
        fresh(mark.findings.as_deref().unwrap_or(after), after, &touched)
    }

    /// [`Session::lint_since`] worded in `l` ([`lines`]): the warnings a write tool replies.
    #[must_use]
    pub fn lint_lines_since(&self, mark: &LintMark, l: &Localizer) -> Vec<String> {
        lines(&self.lint_since(mark), self.deck(), l)
    }
}

/// The findings of `after` that are new since `before`, or on a slide of `touched` (added or
/// edited): what a change is answerable for. A finding on an untouched slide that was already
/// there is left out, so a reply does not repeat the whole deck's.
#[must_use]
pub fn fresh<S: BuildHasher>(before: &[Finding], after: &[Finding], touched: &HashSet<&str, S>) -> Vec<Finding> {
    let known: HashSet<&Finding> = before.iter().collect();
    after.iter().filter(|f| touched.contains(f.slide.as_str()) || !known.contains(f)).cloned().collect()
}

/// One localized, actionable line per finding: the slide (number and id), the element, what is
/// wrong and what to do. Deck text (ids, the placeholder) goes through `bounds::label`. A
/// finding on a slide `deck` no longer has describes another deck: it is left out.
#[must_use]
pub fn lines(findings: &[Finding], deck: &Deck, l: &Localizer) -> Vec<String> {
    let numbers: HashMap<&str, usize> = deck.slides.iter().enumerate().map(|(i, s)| (s.id.as_str(), i + 1)).collect();
    findings
        .iter()
        .filter_map(|f| {
            let number = *numbers.get(f.slide.as_str())?;
            Some(line(f, number, l))
        })
        .collect()
}

fn line(f: &Finding, number: usize, l: &Localizer) -> String {
    let at = match &f.element {
        Some(e) => l.tr_with(
            "lint-at-element",
            &[("number", number.into()), ("slide", label(&f.slide).into()), ("element", label(e).into())],
        ),
        None => l.tr_with("lint-at-slide", &[("number", number.into()), ("slide", label(&f.slide).into())]),
    };
    let at = ("at", at.into());
    match &f.kind {
        FindingKind::Underfilled { fill_pct } => l.tr_with("lint-underfilled", &[at, ("fill", (*fill_pct).into())]),
        FindingKind::Overflow { side, pt } => {
            l.tr_with("lint-overflow", &[at, ("side", side.as_str().into()), ("pt", (*pt).into())])
        }
        FindingKind::Overlap { with, pct } => {
            l.tr_with("lint-overlap", &[at, ("with", label(with).into()), ("pct", (*pct).into())])
        }
        FindingKind::Placeholder { field, text } => {
            l.tr_with("lint-placeholder", &[at, ("field", label(field).into()), ("text", label(text).into())])
        }
        FindingKind::TitleCount { said, shown } => {
            l.tr_with("lint-title-count", &[at, ("said", (*said).into()), ("shown", (*shown).into())])
        }
    }
}

/// The number of findings per rule key ([`FindingKind::KEYS`]), every key present.
#[must_use]
pub fn counts(findings: &[Finding]) -> BTreeMap<String, u32> {
    let mut out: BTreeMap<String, u32> = FindingKind::KEYS.iter().map(|k| ((*k).to_owned(), 0)).collect();
    for f in findings {
        if let Some(n) = out.get_mut(f.kind.key()) {
            *n = n.saturating_add(1);
        }
    }
    out
}

#[cfg(test)]
#[path = "lint_tests.rs"]
mod lint_tests;
