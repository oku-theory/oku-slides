//! What a step leaves: its cost, the slides it changed, its checkpoint and its files.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::time::{Duration, Instant};

use color_eyre::eyre::{Result, eyre};
use oku_slides_core::{UsageRecord, UsageRoute};
use oku_slides_i18n::Localizer;
use oku_slides_platform::storage::Storage;
use oku_slides_replay::{
    AgentSpec, CHECKPOINT_FILE, CacheTokens, Decision, FulfilmentStep, ReplayError, SlideShot, safe_name, step_dir,
    write_bytes, write_json,
};
use serde_json::Value;
use sha2::{Digest, Sha256};
use time::OffsetDateTime;

use crate::replay::errors::localize_replay;
use crate::replay::turn::Tab;

/// How often, and how long, the step waits for its turn's usage record.
const LEDGER_POLL: Duration = Duration::from_millis(50);
const LEDGER_WAIT: Duration = Duration::from_secs(2);

/// The warning of a step whose turn left no usage record (or one without a USD cost).
pub(crate) const USAGE_MISSING: &str = "usage-missing";

/// The warning of a step the router could not decide: its turn went to the complex agent.
pub(crate) const ROUTER_FALLBACK: &str = "router-fallback";

/// SHA-256 of `bytes`, hex.
pub(crate) fn sha256_hex(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

/// The turns of the tab's usage ledger.
pub(crate) fn ledger_turns(tab: &Tab<'_>, l: &Localizer) -> Result<BTreeSet<String>> {
    tab.session(l, |s| {
        Ok(s.usage_ledger().map(|u| u.records().map(|r| r.turn.to_string()).collect()).unwrap_or_default())
    })
}

/// The records of a step's own turns: not in `before`, filed at or after `since`, its prompt time.
///
/// A record carries no turn number; one filed before the prompt (an earlier turn's, late into the
/// ledger) is never charged to this step.
pub(crate) fn step_records<'r>(
    records: impl Iterator<Item = &'r UsageRecord>,
    before: &BTreeSet<String>,
    since: OffsetDateTime,
) -> Vec<UsageRecord> {
    records.filter(|r| r.at >= since && !before.contains(&r.turn.to_string())).cloned().collect()
}

/// The step's usage: its own records (see [`step_records`]), waited for a little.
pub(crate) fn new_usage(
    tab: &mut Tab<'_>,
    before: &BTreeSet<String>,
    since: OffsetDateTime,
    l: &Localizer,
) -> Result<Vec<UsageRecord>> {
    let deadline = Instant::now() + LEDGER_WAIT;
    loop {
        let fresh = tab.session(l, |s| {
            Ok(s.usage_ledger().map(|u| step_records(u.records(), before, since)).unwrap_or_default())
        })?;
        if !fresh.is_empty() || Instant::now() >= deadline {
            return Ok(fresh);
        }
        std::thread::sleep(LEDGER_POLL);
        tab.settle();
    }
}

/// A turn that ran on another model than the one its target asked for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct OtherModel {
    /// The model the turn's target asked for.
    pub asked: String,
    /// The model the agent named; `None`: it named none.
    pub used: Option<String>,
}

/// The first record of `records` not run on the model its target asked for; `None` when every
/// record that asked for one ran on it.
///
/// A record's target is the side of `agent` its route names; a record without a route went to
/// the complex side, the only one when nothing is routed. A target that asks no model accepts any.
/// The agent may ignore a model id it does not offer: the run must not go on with another.
pub(crate) fn other_model(records: &[UsageRecord], agent: &AgentSpec) -> Option<OtherModel> {
    records.iter().find_map(|r| {
        let role = r.route.as_ref().map_or("complex", |route| route.role.as_str());
        let asked = agent.model_of(role)?;
        (r.model.as_deref() != Some(asked)).then(|| OtherModel { asked: asked.to_owned(), used: r.model.clone() })
    })
}

/// What ran a step's turn: the router's choice, and the agent and model that served it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(crate) struct Ran {
    pub route: Option<UsageRoute>,
    pub agent: Option<String>,
    pub model: Option<String>,
}

/// The first routed record of `records`, else the first one; nothing when there is none.
pub(crate) fn ran(records: &[UsageRecord]) -> Ran {
    let Some(record) = records.iter().find(|r| r.route.is_some()).or_else(|| records.first()) else {
        return Ran::default();
    };
    Ran { route: record.route.clone(), agent: Some(record.agent.clone()), model: record.model.clone() }
}

/// The USD cost and the tokens of `records`; each `None` unless every record has it.
pub(crate) fn usage_totals(records: &[UsageRecord]) -> (Option<f64>, Option<u64>) {
    if records.is_empty() {
        return (None, None);
    }
    let cost =
        records.iter().map(|r| r.cost.as_ref().filter(|c| c.currency == "USD").map(|c| c.amount)).sum::<Option<f64>>();
    let tokens = records.iter().map(|r| r.tokens.map(|t| t.total)).sum::<Option<u64>>();
    (cost, tokens)
}

/// What the fulfilment judge did in a step: one outcome per record that has one, in order, and
/// their USD cost; the cost is `None` unless every judged record has it. `None`: it did not run.
pub(crate) fn fulfilment_step(records: &[UsageRecord]) -> Option<FulfilmentStep> {
    let judged: Vec<_> = records.iter().filter_map(|r| r.fulfilment.as_ref()).collect();
    if judged.is_empty() {
        return None;
    }
    let cost_usd = judged
        .iter()
        .map(|f| f.cost.as_ref().filter(|c| c.currency == "USD").map(|c| c.amount))
        .try_fold(0.0, |sum, amount| amount.map(|a| sum + a));
    Some(FulfilmentStep { cost_usd, outcomes: judged.iter().map(|f| f.outcome.clone()).collect() })
}

/// The cache tokens of `records` together; `None` unless every record reports its input's
/// cache read and write. ACP leaves open whether `input` counts the cache; Claude agents
/// report it without, the share's denominator assumes so.
pub(crate) fn usage_cache(records: &[UsageRecord]) -> Option<CacheTokens> {
    if records.is_empty() {
        return None;
    }
    records.iter().try_fold(CacheTokens::default(), |sum, r| {
        let t = r.tokens.as_ref()?;
        Some(sum.plus(CacheTokens { input: t.input, read: t.cache_read?, write: t.cache_write? }))
    })
}

/// A slide after a step: its new PNG, or the shot of the step it last changed at.
pub(crate) enum Picture {
    New(Vec<u8>),
    Same(SlideShot),
}

/// The deck after a step, read under one lock.
pub(crate) struct DeckState {
    /// The snapshot, as the interface reads it.
    pub snapshot: Value,
    /// The deck's warnings.
    pub warnings: Vec<String>,
    /// Slide lint findings per rule; `None` before any render.
    pub lint: Option<BTreeMap<String, u32>>,
    /// How many of those block ([`oku_slides_session::lint::blocking`]); `None` with `lint`.
    pub lint_blocking: Option<u32>,
    /// Each slide's id, page hash and picture, in order.
    pub slides: Vec<(String, Option<u128>, Picture)>,
}

/// Reads the deck, renders the slides whose page changed since `previous`, writes the checkpoint.
pub(crate) fn capture(
    tab: &Tab<'_>,
    previous: &BTreeMap<String, (Option<u128>, SlideShot)>,
    checkpoint: &Path,
    l: &Localizer,
) -> Result<DeckState> {
    let (snapshot, warnings, lint, lint_blocking, slides) = tab.session(l, |s| {
        let found = s.linted()?;
        let lint = found.map(oku_slides_session::lint::counts);
        let lint_blocking = found.map(oku_slides_session::lint::blocking);
        let (snapshot, warnings, pages) = {
            let view = s.snapshot();
            let warnings: Vec<String> = view.warnings.iter().map(|w| w.text.clone()).collect();
            let pages: Vec<(String, Option<u128>)> = view.slides.iter().map(|v| (v.id.to_owned(), v.hash.0)).collect();
            (serde_json::to_value(&view), warnings, pages)
        };
        let mut slides = Vec::with_capacity(pages.len());
        for (id, hash) in pages {
            let earlier = previous.get(&id).filter(|(h, _)| hash.is_some() && *h == hash);
            let picture = match earlier {
                Some((_, shot)) => Picture::Same(SlideShot { changed: false, ..shot.clone() }),
                None => Picture::New(s.png(&id)?),
            };
            slides.push((id, hash, picture));
        }
        s.save_copy(checkpoint)?;
        Ok((snapshot, warnings, lint, lint_blocking, slides))
    })?;
    let snapshot = snapshot
        .map_err(|e| eyre!(localize_replay(&ReplayError::write(&checkpoint.with_file_name("deck.json"), e), l)))?;
    Ok(DeckState { snapshot, warnings, lint, lint_blocking, slides })
}

/// Writes the new PNGs; returns every slide's shot and updates `previous`.
pub(crate) fn write_shots(
    storage: &Storage,
    run_dir: &Path,
    step: u32,
    slides: Vec<(String, Option<u128>, Picture)>,
    previous: &mut BTreeMap<String, (Option<u128>, SlideShot)>,
) -> Result<Vec<SlideShot>, ReplayError> {
    let mut shots = Vec::with_capacity(slides.len());
    for (n, (id, hash, picture)) in slides.into_iter().enumerate() {
        let shot = match picture {
            Picture::New(png) => {
                let file = format!("step-{step:03}/slides/{:02}-{}.png", n + 1, safe_name(&id));
                let sha256 = sha256_hex(&png);
                write_bytes(storage, &run_dir.join(&file), png)?;
                SlideShot { slide: id.clone(), file, sha256, changed: true }
            }
            Picture::Same(shot) => shot,
        };
        previous.insert(id, (hash, shot.clone()));
        shots.push(shot);
    }
    Ok(shots)
}

/// A step's own files, next to its slides and checkpoint.
pub(crate) struct StepFiles<'a> {
    pub answers: &'a [Decision],
    pub usage: &'a [UsageRecord],
    pub transcript: &'a [Value],
    pub deck: &'a Value,
}

/// Writes `answers.json`, `usage.json`, `transcript.jsonl` and `deck.json` in the step's folder.
pub(crate) fn write_step_files(
    storage: &Storage,
    run_dir: &Path,
    step: u32,
    files: &StepFiles<'_>,
) -> Result<(), ReplayError> {
    let dir = step_dir(run_dir, step);
    write_json(storage, &dir.join("answers.json"), &files.answers)?;
    write_json(storage, &dir.join("usage.json"), &files.usage)?;
    write_json(storage, &dir.join("deck.json"), files.deck)?;
    let path = dir.join("transcript.jsonl");
    let mut lines = Vec::new();
    for line in files.transcript {
        serde_json::to_writer(&mut lines, line).map_err(|e| ReplayError::write(&path, e))?;
        lines.push(b'\n');
    }
    write_bytes(storage, &path, lines)
}

/// The checkpoint of step `step`, relative to the agent folder.
pub(crate) fn checkpoint_relative(step: u32) -> String {
    format!("step-{step:03}/{CHECKPOINT_FILE}")
}

#[cfg(test)]
#[path = "step_tests.rs"]
mod step_tests;
