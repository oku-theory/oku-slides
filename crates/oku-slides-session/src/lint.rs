//! The slide lint of the installed deck render ([`oku_slides_render::lint`], run by the render
//! worker): what a change brought ([`Session::lint_since`]), worded for the agent ([`lines`]),
//! counted per rule for replay ([`counts`]); with a write's render left identical and the slide
//! numbers it moved, what a write tool replies ([`Session::write_check`]).

use std::collections::{BTreeMap, HashMap, HashSet};
use std::hash::BuildHasher;

use oku_slides_core::{Deck, Namespace, PackPin, Slide, ThemePin};
use oku_slides_i18n::Localizer;
use oku_slides_render_worker::RemoteCompiled;

pub use oku_slides_render::{Finding, FindingKind, LintThresholds, OverflowSide, ParamFault};

use crate::Session;
use crate::agent::bounds::{label, quoted};
use crate::derived::QueryStatus;

/// Slides [`numbering`] lists; the others are counted.
pub(crate) const MAX_NUMBERED: usize = 60;
/// Bytes [`numbering`] writes at most: hostile ids escape long, on every turn.
pub(crate) const MAX_NUMBERING_BYTES: usize = 4096;
/// Slides an unchanged line names; the others are counted.
const MAX_UNCHANGED_NAMED: usize = 8;
/// An id is quoted whole up to this length: clipped shorter, it would no longer resolve.
const ID_QUOTE_MAX: usize = 200;

/// The state a change is compared with ([`Session::lint_mark`]): findings and slides before it.
#[derive(Debug, Clone, Default)]
pub struct LintMark {
    /// `None` when the deck was not rendered yet: nothing is known to be old.
    findings: Option<Vec<Finding>>,
    slides: HashMap<String, Slide>,
    /// Slide ids in deck order.
    order: Vec<String>,
    /// What each slide's pages draw (`RemoteCompiled::page_look`); `None` when unknown.
    looks: HashMap<String, Option<Vec<u128>>>,
    look: Look,
    /// The session's render count; `None` when the deck was not rendered yet.
    render: Option<u64>,
}

/// The deck-wide settings that change how slides look: theme, tokens, packs. A new deck-wide
/// render input belongs here, or a write changing only it is not reported unchanged.
#[derive(Debug, Clone, Default, PartialEq)]
struct Look {
    theme: Option<Namespace>,
    themes: BTreeMap<Namespace, ThemePin>,
    tokens: serde_json::Value,
    widgets: BTreeMap<Namespace, PackPin>,
    layouts: BTreeMap<Namespace, PackPin>,
}

impl Look {
    fn of(deck: &Deck) -> Self {
        Self {
            theme: deck.theme.clone(),
            themes: deck.themes.clone(),
            tokens: deck.tokens.clone(),
            widgets: deck.widgets.clone(),
            layouts: deck.layouts.clone(),
        }
    }
}

/// The deck state the installed render drew ([`Session::install`]): a render the deck has moved
/// past since (an undo, redo, merge or restore whose render failed) is not trusted by a mark.
/// A copy of the slides, like the one each [`LintMark`] takes: a write renders before it commits,
/// so no replica version names the rendered state.
#[derive(Debug, Clone, Default)]
pub(crate) struct Drawn {
    slides: Vec<Slide>,
    look: Look,
}

impl Drawn {
    /// The state `deck` is in, as a render of it draws.
    pub(crate) fn of(deck: &Deck) -> Self {
        Self { slides: deck.slides.clone(), look: Look::of(deck) }
    }

    /// Whether `deck` is still the state this render drew.
    fn describes(&self, deck: &Deck) -> bool {
        self.slides == deck.slides && self.look == Look::of(deck)
    }
}

/// What a write tool tells the agent after a write ([`Session::write_check`]).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WriteCheck {
    /// The write left the render identical: which slides, or the deck, and what to check.
    pub unchanged: Option<String>,
    /// The lint findings the write is answerable for ([`lines`]).
    pub warnings: Vec<String>,
    /// The slide numbers ([`numbering`]) when the write added, removed or moved slides.
    pub slides: Option<Vec<String>>,
}

impl WriteCheck {
    /// Whether there is nothing to tell.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.unchanged.is_none() && self.warnings.is_empty() && self.slides.is_none()
    }
}

/// A write whose render is identical to the mark's ([`Session::unchanged_since`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Unchanged {
    /// Slides whose model changed (notes aside), in deck order.
    Slides(Vec<String>),
    /// No slide changed; the deck's theme, tokens or packs did.
    Deck,
}

impl Session {
    /// The findings of the installed deck render, in deck order; `None` before any render.
    #[must_use]
    pub fn lint(&self) -> Option<&[Finding]> {
        self.compiled.as_ref().map(RemoteCompiled::lint)
    }

    /// The findings and slides now, for [`Session::lint_since`] after a change. A render that
    /// no longer draws the deck ([`Drawn`]) is left out, as if the deck were not rendered yet.
    #[must_use]
    pub fn lint_mark(&self) -> LintMark {
        let deck = self.deck();
        let current = self.renders_deck();
        LintMark {
            findings: self.lint().filter(|_| current).map(<[Finding]>::to_vec),
            slides: deck.slides.iter().map(|s| (s.id.clone(), s.clone())).collect(),
            order: deck.slides.iter().map(|s| s.id.clone()).collect(),
            looks: if current { self.page_looks() } else { HashMap::new() },
            look: Look::of(deck),
            render: current.then_some(self.renders),
        }
    }

    /// Whether the installed render draws the deck as it is now.
    fn renders_deck(&self) -> bool {
        self.compiled.is_some() && self.drawn.describes(self.deck())
    }

    /// What each slide's pages draw in the installed render, by slide id: from its page to the
    /// next slide's, so content run onto another page counts.
    fn page_looks(&self) -> HashMap<String, Option<Vec<u128>>> {
        let Some(compiled) = &self.compiled else { return HashMap::new() };
        let mut slides: Vec<_> = compiled.layout().slides.iter().collect();
        slides.sort_by_key(|p| p.page);
        let ends = slides.iter().skip(1).map(|p| p.page.saturating_sub(1)).chain([compiled.page_count()]);
        slides
            .iter()
            .zip(ends)
            .map(|(p, end)| {
                let pages = p.page.checked_sub(1).map(|start| (start..end.max(p.page)).map(|i| compiled.page_look(i)));
                (p.slide.clone(), pages.and_then(Iterator::collect))
            })
            .collect()
    }

    /// The write since `mark` left the whole render identical: the slides it changed, or the
    /// deck when it changed only the look. Unknown is not unchanged: nothing when no render
    /// landed since the mark, a query is pending, the slides differ in ids or order, or a
    /// slide's page is unknown or differs, or the installed render no longer draws the deck.
    pub(crate) fn unchanged_since(&self, mark: &LintMark) -> Option<Unchanged> {
        let rendered = mark.render.is_some_and(|before| self.renders_deck() && self.renders != before);
        let pending = || self.query_statuses().values().any(|s| matches!(s, QueryStatus::Pending));
        let deck = self.deck();
        let same_order = || deck.slides.iter().map(|s| &s.id).eq(mark.order.iter());
        let looks = self.page_looks();
        let identical = || {
            deck.slides.iter().all(|s| {
                let now = looks.get(&s.id).and_then(Option::as_ref);
                now.is_some() && mark.looks.get(&s.id).and_then(Option::as_ref) == now
            })
        };
        if !rendered || pending() || !same_order() || !identical() {
            return None;
        }
        let changed: Vec<String> = deck
            .slides
            .iter()
            // Every slide field but notes, which the render does not draw.
            .filter(|s| mark.slides.get(&s.id).is_none_or(|old| old.kind != s.kind || old.params != s.params))
            .map(|s| s.id.clone())
            .collect();
        if !changed.is_empty() {
            Some(Unchanged::Slides(changed))
        } else if mark.look != Look::of(deck) {
            Some(Unchanged::Deck)
        } else {
            None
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

    /// What a write tool replies after a write since `mark`, worded in `l`: the render left
    /// identical ([`Session::unchanged_since`]), the lint warnings ([`Session::lint_since`]) and
    /// the slide numbers when the slide ids or their order changed.
    #[must_use]
    pub fn write_check(&self, mark: &LintMark, l: &Localizer) -> WriteCheck {
        let deck = self.deck();
        let unchanged = self.unchanged_since(mark).map(|u| match u {
            Unchanged::Slides(ids) => unchanged_slides_line(&ids, deck, l),
            Unchanged::Deck => l.tr("lint-unchanged-deck"),
        });
        let moved = !deck.slides.iter().map(|s| &s.id).eq(mark.order.iter());
        WriteCheck {
            unchanged,
            warnings: lines(&self.lint_since(mark), deck, l),
            slides: moved.then(|| numbering(deck, &moved_focus(deck, &mark.order))),
        }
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
        FindingKind::Param { param, fault } => {
            let param = ("param", label(param).into());
            match fault {
                ParamFault::WeightsCount { parts, columns } => l.tr_with(
                    "lint-param-weights-count",
                    &[at, param, ("parts", (*parts).into()), ("columns", (*columns).into())],
                ),
                ParamFault::ZeroTotal => l.tr_with("lint-param-zero-total", &[at, param]),
                ParamFault::NegativeValue => l.tr_with("lint-param-negative-value", &[at, param]),
                ParamFault::MissingTarget => l.tr_with("lint-param-missing-target", &[at, param]),
                ParamFault::TargetNotPositive => l.tr_with("lint-param-target-not-positive", &[at, param]),
                ParamFault::UnknownEndpoint { from, to } => l.tr_with(
                    "lint-param-unknown-endpoint",
                    &[at, param, ("from", label(from).into()), ("to", label(to).into())],
                ),
                ParamFault::SelfLink { key } => {
                    l.tr_with("lint-param-self-link", &[at, param, ("key", label(key).into())])
                }
                ParamFault::DuplicateLink { from, to } => l.tr_with(
                    "lint-param-duplicate-link",
                    &[at, param, ("from", label(from).into()), ("to", label(to).into())],
                ),
                ParamFault::Cycle { from, to } => {
                    l.tr_with("lint-param-cycle", &[at, param, ("from", label(from).into()), ("to", label(to).into())])
                }
                ParamFault::DuplicateKey { key } => {
                    l.tr_with("lint-param-duplicate-key", &[at, param, ("key", label(key).into())])
                }
                ParamFault::MissingCells { found, expected } => l.tr_with(
                    "lint-param-missing-cells",
                    &[at, param, ("found", (*found).into()), ("expected", (*expected).into())],
                ),
                ParamFault::ExtraCells { found, expected } => l.tr_with(
                    "lint-param-extra-cells",
                    &[at, param, ("found", (*found).into()), ("expected", (*expected).into())],
                ),
                ParamFault::SeveralRecommended { count } => {
                    l.tr_with("lint-param-several-recommended", &[at, param, ("count", (*count).into())])
                }
                ParamFault::SpanColumns { span, columns } => l.tr_with(
                    "lint-param-span-columns",
                    &[at, param, ("span", (*span).into()), ("columns", (*columns).into())],
                ),
            }
        }
    }
}

/// The unchanged line naming the slides of `deck` among `ids`, in deck order (number and id, at
/// most [`MAX_UNCHANGED_NAMED`], the rest counted).
fn unchanged_slides_line(ids: &[String], deck: &Deck, l: &Localizer) -> String {
    let wanted: HashSet<&str> = ids.iter().map(String::as_str).collect();
    let found: Vec<(usize, &str)> = deck
        .slides
        .iter()
        .enumerate()
        .filter(|(_, s)| wanted.contains(s.id.as_str()))
        .map(|(i, s)| (i + 1, s.id.as_str()))
        .collect();
    let mut named: Vec<String> = found
        .iter()
        .take(MAX_UNCHANGED_NAMED)
        .map(|&(number, id)| l.tr_with("lint-at-slide", &[("number", number.into()), ("slide", label(id).into())]))
        .collect();
    let more = found.len().saturating_sub(MAX_UNCHANGED_NAMED);
    if more > 0 {
        named.push(format!("+{more}"));
    }
    l.tr_with("lint-unchanged-slides", &[("slides", named.join(", ").into())])
}

/// The deck's slide numbers, `1 "id"` in deck order, ids quoted like the agent context's other
/// deck strings. At most [`MAX_NUMBERED`] entries within [`MAX_NUMBERING_BYTES`] (entries only),
/// taken nearest a `focus` position first, ties to the earlier one; slide 1 is taken first. Each
/// run of skipped slides becomes one `… +k` marker, outside the caps (at most one per entry,
/// plus one). Without a focus, the first slides. A focus past the deck means its last slide.
pub(crate) fn numbering(deck: &Deck, focus: &[usize]) -> Vec<String> {
    let Some(last) = deck.slides.len().checked_sub(1) else {
        return Vec::new();
    };
    let mut focus: Vec<usize> = focus.iter().map(|&f| f.min(last)).collect();
    focus.sort_unstable();
    focus.dedup();
    let distance = |i: usize| {
        let at = focus.partition_point(|&f| f < i);
        let after = focus.get(at).map(|&f| f - i);
        let before = at.checked_sub(1).and_then(|b| focus.get(b)).map(|&f| i - f);
        after.into_iter().chain(before).min().unwrap_or(i)
    };
    let mut order: Vec<usize> = (0..=last).collect();
    order.sort_by_cached_key(|&i| (if i == 0 { 0 } else { distance(i) }, i));
    let mut listed = BTreeMap::new();
    let mut bytes = 0;
    for i in order.into_iter().take(MAX_NUMBERED) {
        let item = format!("{} {}", i + 1, quoted(&deck.slides[i].id, ID_QUOTE_MAX));
        bytes += item.len();
        if bytes > MAX_NUMBERING_BYTES {
            break;
        }
        listed.insert(i, item);
    }
    let mut out = Vec::new();
    let mut next = 0;
    for (i, item) in listed {
        if i > next {
            out.push(format!("… +{}", i - next));
        }
        out.push(item);
        next = i + 1;
    }
    if last >= next {
        out.push(format!("… +{}", last + 1 - next));
    }
    out
}

/// Where a write moved the deck's slides from `order` (ids before it): the positions of the
/// slides it added, and the first and last positions whose slide changed. After a removal at
/// the end, the last one is past the deck: [`numbering`] reads it as the last slide.
fn moved_focus(deck: &Deck, order: &[String]) -> Vec<usize> {
    let before: HashSet<&str> = order.iter().map(String::as_str).collect();
    let differs = |i: &usize| order.get(*i) != deck.slides.get(*i).map(|s| &s.id);
    let span = 0..deck.slides.len().max(order.len());
    let mut focus: Vec<usize> =
        deck.slides.iter().enumerate().filter(|(_, s)| !before.contains(s.id.as_str())).map(|(i, _)| i).collect();
    focus.extend(span.clone().find(differs));
    focus.extend(span.rev().find(differs));
    focus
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
