//! The slide lint of the installed deck render ([`oku_slides_render::lint`], run by the render
//! worker): what a change brought ([`Session::lint_since`]), worded for the agent ([`lines`]),
//! counted per rule for replay ([`counts`]); with a write's render left identical and the slide
//! numbers it moved, what a write tool replies (`Session::write_check`).

use std::collections::{BTreeMap, HashMap, HashSet};
use std::hash::BuildHasher;
use std::io;
use std::ops::{Deref, DerefMut};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use oku_slides_core::{Deck, Namespace, PackPin, Slide, ThemePin};
use oku_slides_i18n::{Localize, Localizer};
use oku_slides_render_worker::RemoteCompiled;
use sha2::{Digest, Sha256};

pub use oku_slides_render::{Finding, FindingKind, LintSeverity, LintThresholds, OverflowSide, ParamFault};

use crate::agent::bounds::{label, quoted};
use crate::derived::QueryStatus;
use crate::{Result, Session};

/// Slides [`numbering`] lists; the others are counted.
pub(crate) const MAX_NUMBERED: usize = 60;
/// Bytes [`numbering`] writes at most: hostile ids escape long, on every turn.
pub(crate) const MAX_NUMBERING_BYTES: usize = 4096;
/// Slides an unchanged line names; the others are counted.
const MAX_UNCHANGED_NAMED: usize = 8;
/// An id is quoted whole up to this length: clipped shorter, it would no longer resolve.
const ID_QUOTE_MAX: usize = 200;

/// The state a change is compared with (`Session::lint_mark`): findings and slides before it.
#[derive(Debug, Clone, Default)]
pub struct LintMark {
    /// `None` when the deck was not rendered yet: nothing is known to be old.
    findings: Option<Vec<Finding>>,
    /// What each slide draws, by id ([`slide_hash`]): a mark keeps no copy of the slides.
    slides: HashMap<String, SlideHash>,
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

/// What a slide draws, hashed ([`slide_hash`]).
pub(crate) type SlideHash = [u8; 32];

/// What a deck view draws: its slides' hashes in deck order, and its look. Equal states draw
/// the same pages.
#[derive(Debug, Clone, Default)]
pub(crate) struct DeckState {
    slides: Vec<(String, SlideHash)>,
    look: Look,
}

impl DeckState {
    fn of(deck: &Deck) -> Self {
        Self { slides: deck.slides.iter().map(|s| (s.id.clone(), slide_hash(s))).collect(), look: Look::of(deck) }
    }
}

/// What the slide lint knows of the renders.
#[derive(Debug, Default)]
pub(crate) struct LintState {
    /// Renders installed so far: a write's lint knows whether its render landed.
    pub(crate) renders: u64,
    /// The generation of the deck view the installed render drew
    /// ([`SourceBundle::deck_generation`]): a render the deck view has moved past since (an
    /// undo, redo, merge or restore whose render failed) is not trusted by a mark. Only the
    /// generation, so installing a render hashes no slide: keystroke renders stay cheap.
    ///
    /// [`SourceBundle::deck_generation`]: oku_slides_core::SourceBundle::deck_generation
    drawn: Option<u64>,
    /// Deck renders carry the lint ([`LintScope`]): linting costs, so a keystroke's render
    /// does not (t-2012).
    pub(crate) lint_renders: bool,
    /// The deck states, computed once per view.
    states: StateCache,
}

impl LintState {
    /// A render of the deck view with generation `generation` was installed.
    pub(crate) fn installed(&mut self, generation: u64) {
        self.renders = self.renders.wrapping_add(1);
        self.drawn = Some(generation);
    }
}

/// The [`DeckState`] of the deck view with generation `.0` ([`SourceBundle::deck_generation`]):
/// computed once per view, whoever asks, not at every question a write asks.
///
/// [`SourceBundle::deck_generation`]: oku_slides_core::SourceBundle::deck_generation
#[derive(Debug, Default)]
pub(crate) struct StateCache {
    slot: Mutex<Option<(u64, Arc<DeckState>)>>,
    /// How many states were computed.
    #[cfg(test)]
    pub(crate) computed: std::sync::atomic::AtomicUsize,
}

impl StateCache {
    /// The state of `deck`, view `generation`.
    fn of(&self, generation: u64, deck: &Deck) -> Arc<DeckState> {
        let mut slot = self.slot.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some((cached, state)) = slot.as_ref()
            && *cached == generation
        {
            return Arc::clone(state);
        }
        #[cfg(test)]
        self.computed.fetch_add(1, Ordering::Relaxed);
        let state = Arc::new(DeckState::of(deck));
        *slot = Some((generation, Arc::clone(&state)));
        state
    }
}

/// Slides whose JSON could not be read, so far: each one hashes to a value no other has.
static UNREADABLE: AtomicU64 = AtomicU64::new(0);

/// What a slide draws, hashed: the whole slide, as it serializes (a field added to `Slide` is
/// covered at once), but its notes, which no render shows. SHA-256 of its canonical JSON: the
/// slide serialized once, its object keys in sorted order, so two slides that differ only by the
/// order of their keys hash alike.
fn slide_hash(slide: &Slide) -> SlideHash {
    let mut hasher = Sha256::new();
    let read = serde_json::to_value(slide).and_then(|mut value| {
        if let Some(fields) = value.as_object_mut() {
            fields.remove("notes");
        }
        canonical(&value, &mut hasher)
    });
    if let Err(error) = read {
        // Plain JSON cannot fail to serialize; if it did, the slide is read as changed.
        tracing::error!(%error, slide = %slide.id, "slide not readable for the lint: read as changed");
        hasher.update(UNREADABLE.fetch_add(1, Ordering::Relaxed).to_le_bytes());
    }
    hasher.finalize().into()
}

/// Feeds `value` to `hasher` as JSON with every object's keys sorted.
fn canonical(value: &serde_json::Value, hasher: &mut Sha256) -> serde_json::Result<()> {
    use serde_json::Value;
    /// An `io::Write` that feeds a hasher.
    struct Feed<'a>(&'a mut Sha256);
    impl io::Write for Feed<'_> {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            self.0.update(buf);
            Ok(buf.len())
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }
    match value {
        Value::Array(items) => {
            hasher.update(b"[");
            for item in items {
                canonical(item, hasher)?;
                hasher.update(b",");
            }
            hasher.update(b"]");
        }
        Value::Object(fields) => {
            let mut sorted: Vec<_> = fields.iter().collect();
            sorted.sort_unstable_by_key(|(key, _)| key.as_str());
            hasher.update(b"{");
            for (key, item) in sorted {
                serde_json::to_writer(Feed(hasher), key)?;
                hasher.update(b":");
                canonical(item, hasher)?;
                hasher.update(b",");
            }
            hasher.update(b"}");
        }
        scalar => serde_json::to_writer(Feed(hasher), scalar)?,
    }
    Ok(())
}

/// What a write tool tells the agent after a write (`Session::write_check`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WriteCheck {
    /// The write left the render identical: which slides, or the deck, and what to check.
    pub unchanged: Option<String>,
    /// The blocking findings ([`LintSeverity::Error`]) the write is answerable for ([`lines`]).
    pub errors: Vec<String>,
    /// The advisory findings ([`LintSeverity::Advisory`]) the write is answerable for ([`lines`]).
    pub warnings: Vec<String>,
    /// Why the lint could not tell what the write brought, worded for the agent: the write
    /// is done all the same (the errors and warnings above are then empty, not none found).
    pub unavailable: Option<String>,
    /// The slide numbers (`numbering`) when the write added, removed or moved slides.
    pub slides: Option<Vec<String>>,
}

impl WriteCheck {
    /// Whether there is nothing to tell.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.unchanged.is_none()
            && self.errors.is_empty()
            && self.warnings.is_empty()
            && self.unavailable.is_none()
            && self.slides.is_none()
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

/// Renders linted for as long as it lives, and as they were before it after: every deck render
/// of a write the agent answers for carries the lint, so its checks reuse the installed render
/// (t-2012), and a write that fails leaves no later render linted. It stands for the session.
struct LintScope<'a> {
    session: &'a mut Session,
    /// Whether renders were linted before the scope opened.
    was: bool,
}

impl<'a> LintScope<'a> {
    fn open(session: &'a mut Session) -> Self {
        let was = std::mem::replace(&mut session.lint_state.lint_renders, true);
        Self { session, was }
    }
}

impl Deref for LintScope<'_> {
    type Target = Session;

    fn deref(&self) -> &Session {
        self.session
    }
}

impl DerefMut for LintScope<'_> {
    fn deref_mut(&mut self) -> &mut Session {
        self.session
    }
}

impl Drop for LintScope<'_> {
    fn drop(&mut self) {
        self.session.lint_state.lint_renders = self.was;
    }
}

impl Session {
    /// The findings of the installed deck render, in deck order; `None` before any render, or
    /// when that render did not lint: only the renders whose findings are read do (t-2012), so
    /// read them through [`Session::linted`].
    #[must_use]
    pub fn lint(&self) -> Option<&[Finding]> {
        self.compiled.as_ref().and_then(RemoteCompiled::lint)
    }

    /// [`Session::lint`], the installed render being linted first when it draws the deck and
    /// did not lint (a keystroke's render): the deck is rendered once more, linted. A render
    /// that no longer draws the deck is not redone: its findings are the old deck's.
    ///
    /// # Errors
    ///
    /// The render's error.
    pub fn linted(&mut self) -> Result<Option<&[Finding]>> {
        if self.lint().is_none() && self.renders_deck() {
            LintScope::open(self).rerender()?;
        }
        Ok(self.lint())
    }

    /// Why the installed render's lint cannot be had, worded in `l`: the lint render's error, or
    /// that the installed render does not draw the deck; `None` when [`Session::lint`] then
    /// holds the findings. A reader of the lint tells this instead of "no findings".
    pub fn lint_gap(&mut self, l: &Localizer) -> Option<String> {
        match self.linted() {
            Ok(Some(_)) => None,
            Ok(None) => {
                tracing::warn!("slide lint: the installed render does not draw the deck");
                Some(l.tr("lint-reason-stale"))
            }
            Err(error) => {
                tracing::warn!(%error, "slide lint: the render could not be linted");
                Some(error.localize(l))
            }
        }
    }

    /// What a write of the agent does (`write`), and what to tell the agent about it, worded in
    /// `l` ([`WriteCheck`]): its renders are linted, so the checks reuse the one it installs. A
    /// write that failed has nothing to check. A lint that cannot be had never fails a write
    /// already done: the check says so (`unavailable`).
    ///
    /// # Errors
    ///
    /// The write's own.
    pub fn checked<T>(&mut self, l: &Localizer, write: impl FnOnce(&mut Self) -> Result<T>) -> Result<(T, WriteCheck)> {
        let mut scope = LintScope::open(self);
        let mark = scope.lint_mark();
        let done = write(&mut scope)?;
        let check = scope.write_check(&mark, l);
        Ok((done, check))
    }

    /// What the deck view draws now; computed once per view ([`StateCache`]).
    pub(crate) fn deck_state(&self) -> Arc<DeckState> {
        self.lint_state.states.of(self.doc.sources.deck_generation(), self.deck())
    }

    /// The findings and slides now, for [`Session::lint_since`] after a change. A render that
    /// no longer draws the deck ([`Session::renders_deck`]) is left out, as if the deck were not rendered yet.
    /// The installed render that cannot be linted is logged and left out the same way: the
    /// change's own render, linted, tells what it brought.
    fn lint_mark(&mut self) -> LintMark {
        if let Err(error) = self.linted() {
            tracing::warn!(%error, "slide lint: the installed render could not be linted; no older finding is known");
        }
        let (deck, state) = (self.deck(), self.deck_state());
        let current = self.renders_deck();
        LintMark {
            findings: self.lint().filter(|_| current).map(<[Finding]>::to_vec),
            slides: state.slides.iter().cloned().collect(),
            order: deck.slides.iter().map(|s| s.id.clone()).collect(),
            looks: if current { self.page_looks() } else { HashMap::new() },
            look: state.look.clone(),
            render: current.then_some(self.lint_state.renders),
        }
    }

    /// Whether the installed render draws the deck as it is now.
    fn renders_deck(&self) -> bool {
        self.compiled.is_some() && self.lint_state.drawn == Some(self.doc.sources.deck_generation())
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
        let rendered = mark.render.is_some_and(|before| self.renders_deck() && self.lint_state.renders != before);
        let pending = || self.query_statuses().values().any(|s| matches!(s, QueryStatus::Pending));
        let (deck, state) = (self.deck(), self.deck_state());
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
        let changed: Vec<String> = touched(mark, &state).into_iter().map(str::to_owned).collect();
        if !changed.is_empty() {
            Some(Unchanged::Slides(changed))
        } else if mark.look != state.look {
            Some(Unchanged::Deck)
        } else {
            None
        }
    }

    /// The findings a change since `mark` made or moved: see [`fresh`]. A mark taken before any
    /// render knows no old finding: only those on touched slides are the change's.
    ///
    /// # Errors
    ///
    /// The render's error, when the installed render had to be linted ([`Session::linted`]).
    pub fn lint_since(&mut self, mark: &LintMark) -> Result<Vec<Finding>> {
        self.linted()?;
        let state = self.deck_state();
        let touched: HashSet<&str> = touched(mark, &state).into_iter().collect();
        Ok(fresh(mark.findings.as_deref(), self.lint().unwrap_or_default(), &touched))
    }

    /// What a write tool replies after a write since `mark`, worded in `l`: the render left
    /// identical ([`Session::unchanged_since`]), the lint findings ([`Session::lint_since`]) and
    /// the slide numbers when the slide ids or their order changed. A lint that could not be had
    /// (the render failed, or does not draw the deck) is logged and told: `unavailable`.
    fn write_check(&mut self, mark: &LintMark, l: &Localizer) -> WriteCheck {
        // Before any render of ours: it would count as the write's.
        let unchanged = self.unchanged_since(mark);
        let found = if self.renders_deck() {
            self.lint_since(mark).map_err(|e| (e.to_string(), e.localize(l)))
        } else {
            Err(("the installed render does not draw the deck".to_owned(), l.tr("lint-reason-stale")))
        };
        let deck = self.deck();
        let unchanged = unchanged.map(|u| match u {
            Unchanged::Slides(ids) => unchanged_slides_line(&ids, deck, l),
            Unchanged::Deck => l.tr("lint-unchanged-deck"),
        });
        let moved = !deck.slides.iter().map(|s| &s.id).eq(mark.order.iter());
        let slides = moved.then(|| numbering(deck, &moved_focus(deck, &mark.order)));
        match found {
            Ok(found) => {
                let (errors, advisories): (Vec<Finding>, Vec<Finding>) =
                    found.into_iter().partition(|f| f.kind.severity() == LintSeverity::Error);
                WriteCheck {
                    unchanged,
                    errors: lines(&errors, deck, l),
                    warnings: lines(&advisories, deck, l),
                    unavailable: None,
                    slides,
                }
            }
            Err((error, reason)) => {
                tracing::warn!(%error, "slide lint unavailable after a write: the reply says so");
                let unavailable = l.tr_with("lint-unavailable", &[("reason", reason.into())]);
                WriteCheck { unchanged, unavailable: Some(unavailable), slides, ..WriteCheck::default() }
            }
        }
    }
}

/// The ids of the slides of `now` that `mark` did not draw so: edited or added, in deck order.
fn touched<'a>(mark: &LintMark, now: &'a DeckState) -> Vec<&'a str> {
    now.slides.iter().filter(|(id, hash)| mark.slides.get(id) != Some(hash)).map(|(id, _)| id.as_str()).collect()
}

/// The findings of `after` that `before` did not have: what a change made or moved (a finding
/// whose measure changed is another one), on a slide it touched or not. An advisory that was
/// already there is left out, on an edited slide too, so a reply does not repeat what the change
/// left alone; a blocking error ([`LintSeverity::Error`]) on a touched slide is always kept.
/// Equal findings count one each (one per faulty item): a change that adds one more of them is
/// answerable for it. Without `before` (no render before the change, nothing known to
/// be old) the findings on a slide of `touched` (added or edited) are the change's.
#[must_use]
pub fn fresh<S: BuildHasher>(
    before: Option<&[Finding]>,
    after: &[Finding],
    touched: &HashSet<&str, S>,
) -> Vec<Finding> {
    let Some(before) = before else {
        return after.iter().filter(|f| touched.contains(f.slide.as_str())).cloned().collect();
    };
    let mut known: HashMap<&Finding, usize> = HashMap::new();
    for f in before {
        *known.entry(f).or_default() += 1;
    }
    after
        .iter()
        .filter(|f| {
            let seen = match known.get_mut(f) {
                Some(left) if *left > 0 => {
                    *left -= 1;
                    true
                }
                _ => false,
            };
            // A blocking error on a slide the write touched is told whether it was there or not.
            !seen || (f.kind.severity() == LintSeverity::Error && touched.contains(f.slide.as_str()))
        })
        .cloned()
        .collect()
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
        FindingKind::EmptyBody { heading_only } => {
            l.tr_with("lint-empty-body", &[at, ("kind", if *heading_only { "headings" } else { "empty" }.into())])
        }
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
                ParamFault::ShortTrend => l.tr_with("lint-param-short-trend", &[at, param]),
                ParamFault::GaugeRange => l.tr_with("lint-param-gauge-range", &[at, param]),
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

/// How many of `findings` block ([`LintSeverity::Error`]): the ones an agent must fix.
#[must_use]
pub fn blocking(findings: &[Finding]) -> u32 {
    let n = findings.iter().filter(|f| f.kind.severity() == LintSeverity::Error).count();
    u32::try_from(n).unwrap_or(u32::MAX)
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
