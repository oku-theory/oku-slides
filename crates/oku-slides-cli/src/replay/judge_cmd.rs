//! Judging a run: the judge command, the reference files copied into the run, and each pass.
//!
//! Files go through Storage, except `std::fs::read_dir` and `std::fs::symlink_metadata` in the
//! reference copy: Storage (OpenDAL) drops symlinks from listings and has no lstat, so a link
//! would be hidden instead of refused.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::num::NonZeroU8;
use std::path::{Path, PathBuf};
use std::time::Duration;

use color_eyre::eyre::Result;
use oku_slides_core::kinds::essentiel;
use oku_slides_platform::storage::{self, Storage, StorageErrorKind};
use oku_slides_platform::{Platform, find_program};
use oku_slides_replay::{
    JudgeInput, JudgeRunner, Judged, PageShot, References, ReplayError, RunRecord, Scenario, SlideShot, StepRecord,
    StepReference, judge, rubric_sha256, safe_name, step_dir, write_json,
};
use tokio::runtime::Runtime;

use crate::out::Out;
use crate::replay::driver::{cli, replay};
use crate::replay::errors::{
    BadJudgeCommandSnafu, JudgeNotFoundSnafu, ReplayCliError, ReplayCliErrorKind, ScenarioMismatchSnafu,
};
use crate::replay::process::{CLAUDE_CONFINED, run_child, runtime};

/// The judge's own program when `--judge` is not given.
const DEFAULT_PROGRAM: &str = "claude";
/// Largest reference file copied into a run.
const MAX_REFERENCE: u64 = 64 * 1024 * 1024;
/// The verdict of a judged step, in its `step-NNN` folder.
const JUDGE_FILE: &str = "judge.json";
/// The deck of a step, in its `step-NNN` folder: the session snapshot the driver writes.
const DECK_FILE: &str = "deck.json";
/// Largest step `deck.json` read.
const MAX_STEP_DECK: u64 = 16 * 1024 * 1024;
/// Most contents and chapter slides a step's judge sees as context: bounds the images per call.
const MAX_CONTEXT_SLIDES: usize = 8;

/// What the `--judge*` options ask for.
pub(crate) struct JudgeOptions {
    /// The judge command line; `None`: `claude -p` with `model`.
    pub command: Option<String>,
    pub model: String,
    /// Per judged step.
    pub samples: NonZeroU8,
    /// On the final deck.
    pub final_samples: NonZeroU8,
    /// Per judged step.
    pub timeout: Duration,
    /// For the final deck.
    pub final_timeout: Duration,
    /// Judges only the final deck (`replay judge --final-only`).
    pub final_only: bool,
}

/// A judge command, checked before the replay starts.
pub(crate) struct JudgeCommand {
    program: PathBuf,
    /// The words after the program of a `--judge` command; `None`: the default command.
    args: Option<Vec<String>>,
    /// What `run.json` records as the judge: the model, or the `--judge` command.
    label: String,
    model: String,
    samples: NonZeroU8,
    final_samples: NonZeroU8,
    timeout: Duration,
    final_timeout: Duration,
    final_only: bool,
}

impl JudgeCommand {
    /// Splits `--judge` (shell words, never run through a shell) and finds its program.
    ///
    /// # Errors
    /// `BadJudgeCommand` for unbalanced quotes or an empty command, `JudgeNotFound` when the
    /// program is not found.
    pub(crate) fn resolve(platform: &Platform, opts: &JudgeOptions) -> Result<Self, ReplayCliError> {
        let (words, text) = match &opts.command {
            Some(text) => {
                let words = shell_words::split(text)
                    .map_err(|e| BadJudgeCommandSnafu { text: text.clone(), message: e.to_string() }.build())?;
                (words, text.clone())
            }
            None => (vec![DEFAULT_PROGRAM.to_owned()], DEFAULT_PROGRAM.to_owned()),
        };
        let Some((name, rest)) = words.split_first() else {
            return Err(BadJudgeCommandSnafu { text, message: "empty command" }.build().into());
        };
        let program = find_program(&platform.storage, Path::new(name), platform.program_path.get())
            .ok_or_else(|| JudgeNotFoundSnafu { program: name.clone() }.build())?;
        Ok(Self {
            program,
            args: opts.command.as_ref().map(|_| rest.to_vec()),
            label: opts.command.clone().unwrap_or_else(|| opts.model.clone()),
            model: opts.model.clone(),
            samples: opts.samples,
            final_samples: opts.final_samples,
            timeout: opts.timeout,
            final_timeout: opts.final_timeout,
            final_only: opts.final_only,
        })
    }

    /// What `run.json` records as the judge.
    pub(crate) fn label(&self) -> &str {
        &self.label
    }

    /// The command line judging the run in `run_dir` (absolute, canonical).
    fn argv(&self, run_dir: &Path) -> Vec<String> {
        match &self.args {
            Some(args) => std::iter::once(self.program.display().to_string()).chain(args.iter().cloned()).collect(),
            None => default_argv(&self.program, &self.model, run_dir),
        }
    }
}

/// `claude -p` answering in JSON, with the Read tool only, confined ([`CLAUDE_CONFINED`]) to the
/// run folder, its working folder, which holds the slides and the reference copies it reads.
pub(crate) fn default_argv(program: &Path, model: &str, run_dir: &Path) -> Vec<String> {
    let read = format!("Read(/{}/**)", run_dir.display());
    let program = program.display().to_string();
    let tools = ["--tools", "Read", "--allowedTools", &read, "--model", model];
    let words = [&program, "-p", "--output-format", "json"].into_iter().chain(CLAUDE_CONFINED).chain(tools);
    words.map(str::to_owned).collect()
}

/// A judge call: the command, in the run folder, with its timeout.
struct CommandJudge<'a> {
    argv: &'a [String],
    cwd: &'a Path,
    timeout: Duration,
    rt: &'a Runtime,
}

impl JudgeRunner for CommandJudge<'_> {
    fn run(&self, prompt: &str) -> Result<String, ReplayError> {
        run_child(self.argv, prompt, self.cwd, self.timeout, self.rt).map_err(|e| match e.kind() {
            ReplayCliErrorKind::ChildTimeout => ReplayError::judge_timeout(self.timeout.as_secs()),
            _ => ReplayError::judge_failed(e.to_string()),
        })
    }
}

/// Copies the reference renders and the `steps`' reference files into `run_dir/reference`.
///
/// # Errors
/// `PathOutsideScenario` for a symbolic link or a file that is not a regular file; `Read` or
/// `Write` when a file cannot be copied.
pub(crate) fn copy_references(
    storage: &Storage,
    scenario: &Scenario,
    steps: &[u32],
    run_dir: &Path,
) -> Result<References, ReplayError> {
    let mut final_slides = Vec::new();
    if let Some(dir) = &scenario.reference_dir {
        for (i, file) in reference_pngs(dir)?.iter().enumerate() {
            let rel = PathBuf::from(format!("reference/final/{:02}-{}.png", i + 1, stem(file)));
            copy_one(storage, None, file, &run_dir.join(&rel))?;
            final_slides.push(rel);
        }
    }
    let mut out = BTreeMap::new();
    for step in scenario.steps.iter().filter(|s| steps.contains(&s.id)) {
        let mut reference = StepReference::default();
        for (i, file) in step.reference.iter().enumerate() {
            let ext = file.extension().map(|e| safe_name(&e.to_string_lossy())).unwrap_or_default();
            let name = if ext.is_empty() { stem(file) } else { format!("{}.{ext}", stem(file)) };
            let rel = PathBuf::from(format!("reference/step-{:03}/{:02}-{name}", step.id, i + 1));
            let bytes = copy_one(storage, Some(step.id), file, &run_dir.join(&rel))?;
            if ext.eq_ignore_ascii_case("png") {
                reference.slides.push(rel);
            } else {
                let body = String::from_utf8(bytes).unwrap_or_else(|_| "(not text: read the file itself)".to_owned());
                // Writing to a String cannot fail.
                let _ = write!(reference.text, "## {}\n\n{body}\n\n", rel.display());
            }
        }
        out.insert(step.id, reference);
    }
    Ok(References { final_slides, steps: out })
}

/// The `.png` files of `dir`, sorted by name; any other file is ignored.
fn reference_pngs(dir: &Path) -> Result<Vec<PathBuf>, ReplayError> {
    let entries = std::fs::read_dir(dir).map_err(|e| ReplayError::read(dir, e))?;
    let mut files = Vec::new();
    for entry in entries {
        let path = entry.map_err(|e| ReplayError::read(dir, e))?.path();
        if path.extension().is_some_and(|e| e.eq_ignore_ascii_case("png")) {
            files.push(path);
        }
    }
    files.sort();
    Ok(files)
}

/// A file name's stem, safe as a file name.
fn stem(path: &Path) -> String {
    safe_name(&path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default())
}

/// Copies `from`, which must be a regular file and no link, to `to`; returns its bytes.
fn copy_one(storage: &Storage, step: Option<u32>, from: &Path, to: &Path) -> Result<Vec<u8>, ReplayError> {
    // `lstat`, not `stat`: a link is refused even when it points into the scenario folder.
    let meta = std::fs::symlink_metadata(from).map_err(|e| ReplayError::read(from, e))?;
    if !meta.file_type().is_file() {
        return Err(ReplayError::outside_scenario(step, from));
    }
    let bytes = storage.read_limited(from, MAX_REFERENCE).map_err(|e| ReplayError::read(from, e))?;
    storage.write_atomic(to, bytes.clone()).map_err(|e| ReplayError::write(to, e))?;
    Ok(bytes)
}

/// Whether a step is judged: as the scenario says, else when one of its slides changed.
fn is_judged(scenario: &Scenario, step: &StepRecord) -> bool {
    let asked = scenario.steps.iter().find(|s| s.id == step.id).and_then(|s| s.judge);
    asked.unwrap_or_else(|| step.shots.iter().any(|s| s.changed))
}

/// Checks that `record` is a run of `scenario`: same name, every step in it.
///
/// # Errors
/// `ScenarioMismatch`.
pub(crate) fn check_scenario(scenario: &Scenario, record: &RunRecord, run_dir: &Path) -> Result<(), ReplayCliError> {
    let mismatch = |reason: String| {
        ScenarioMismatchSnafu { scenario: scenario.name.clone(), run: run_dir.display().to_string(), reason }.build()
    };
    if record.meta.scenario != scenario.name {
        return Err(mismatch(format!("the run replayed {}", record.meta.scenario)).into());
    }
    if let Some(step) = record.steps.iter().find(|r| !scenario.steps.iter().any(|s| s.id == r.id)) {
        return Err(mismatch(format!("step {} is not in the scenario", step.id)).into());
    }
    Ok(())
}

/// Judges the run in `run_dir`: each judged step, then the final deck; saves as it goes. Returns
/// the reference files it copied into the run, for the report.
///
/// The old verdicts are dropped first and the judge is named in `run.json` only by the last
/// save, so an interrupted pass leaves verdicts attributed to no judge, never to a wrong one.
/// With `--final-only`, only the final deck is judged: the steps' old verdicts are dropped all the
/// same, as they may come from another judge.
///
/// # Errors
/// A run of another scenario, a reference file refused, or a file that cannot be written.
/// A judge that fails or does not answer leaves the pass `Unjudged`, not an error.
pub(crate) fn judge_run(
    platform: &Platform,
    scenario: &Scenario,
    record: &mut RunRecord,
    run_dir: &Path,
    command: &JudgeCommand,
    out: &mut Out<'_>,
) -> Result<References> {
    let l = out.localizer();
    let storage = &platform.storage;
    check_scenario(scenario, record, run_dir).map_err(|e| cli(e, l))?;
    let run_dir = storage::canonical(run_dir).map_err(|e| replay(&ReplayError::read(run_dir, e), l))?;
    let judged: Vec<u32> = if command.final_only {
        Vec::new()
    } else {
        record.steps.iter().filter(|s| is_judged(scenario, s)).map(|s| s.id).collect()
    };
    let refs = copy_references(storage, scenario, &judged, &run_dir).map_err(|e| replay(&e, l))?;
    let agent = &record.meta.agent;
    if [&agent.simple, &agent.complex].iter().any(|t| t.model.as_deref() == Some(command.label.as_str())) {
        tracing::warn!(model = command.label, "replay: the judge is the model it judges");
    }
    // Every step's slides are picked before the old verdicts go, so a bad deck.json leaves them.
    let mut picks = BTreeMap::new();
    let mut final_pick = None;
    let last_id = record.steps.last().map(|s| s.id);
    for step in record.steps.iter().filter(|s| judged.contains(&s.id) || Some(s.id) == last_id) {
        let deck = StepDeck::load(storage, &run_dir, step.id).map_err(|e| replay(&e, l))?;
        if judged.contains(&step.id) {
            picks.insert(step.id, step_slides(&deck, &step.shots, false).map_err(|e| replay(&e, l))?);
        }
        if Some(step.id) == last_id {
            final_pick = Some(step_slides(&deck, &step.shots, true).map_err(|e| replay(&e, l))?);
        }
    }
    // A verdict is never attributed to a judge that did not give it, even when this pass is
    // interrupted: the old verdicts go first, and the judge is named with the last save.
    clear_verdicts(storage, record, &run_dir).map_err(|e| replay(&e, l))?;
    let argv = command.argv(&run_dir);
    let rt = runtime()?;
    let step_judge = CommandJudge { argv: &argv, cwd: &run_dir, timeout: command.timeout, rt: &rt };
    let empty = StepReference::default();
    for i in 0..record.steps.len() {
        let id = record.steps[i].id;
        let Some(pick) = picks.remove(&id) else { continue };
        let Some(step) = scenario.steps.iter().find(|s| s.id == id) else { continue };
        let done = &record.steps[i];
        let reference = refs.steps.get(&id).unwrap_or(&empty);
        let input = JudgeInput {
            prompt: step.prompt.clone(),
            note: step.note.clone(),
            expect: step.expect.clone(),
            reference_text: reference.text.clone(),
            reference_slides: reference.slides.clone(),
            warnings: done.warnings.clone(),
            final_pass: false,
            slides: pick.slides,
            context: pick.context,
            context_omitted: pick.omitted,
        };
        let outcome = judge_pass(&step_judge, &input, scenario, command.samples);
        write_json(storage, &step_dir(&run_dir, id).join(JUDGE_FILE), &outcome).map_err(|e| replay(&e, l))?;
        print_pass(out, Some(id), &outcome)?;
        record.steps[i].judged = Some(outcome);
        write_json(storage, &step_dir(&run_dir, id).join("step.json"), &record.steps[i]).map_err(|e| replay(&e, l))?;
        record.save(storage, &run_dir).map_err(|e| replay(&e, l))?;
    }
    if let (Some(last), Some(pick)) = (record.steps.last(), final_pick) {
        let mut expect: Vec<String> = Vec::new();
        let mut prompts = Vec::new();
        for step in scenario.steps.iter().filter(|s| record.steps.iter().any(|r| r.id == s.id && !r.skipped)) {
            prompts.push(format!("[step {}] {}", step.id, step.prompt));
            expect.extend(step.expect.iter().filter(|e| !expect.contains(e)).cloned().collect::<Vec<_>>());
        }
        let input = JudgeInput {
            prompt: prompts.join("\n\n"),
            note: String::new(),
            expect,
            reference_text: String::new(),
            slides: pick.slides,
            context: pick.context,
            context_omitted: pick.omitted,
            reference_slides: final_references(scenario, last.id, &refs),
            warnings: last.warnings.clone(),
            final_pass: true,
        };
        let final_judge = CommandJudge { timeout: command.final_timeout, ..step_judge };
        let judged = judge_pass(&final_judge, &input, scenario, command.final_samples);
        print_pass(out, None, &judged)?;
        record.final_judged = Some(judged);
    }
    record.meta.judge_model = Some(command.label.clone());
    record.meta.rubric_sha256 = Some(rubric_sha256());
    record.save(storage, &run_dir).map_err(|e| replay(&e, l))?;
    Ok(refs)
}

/// A step's `deck.json`, read for what picks the judged and context slides: each slide's id,
/// layout kind and page.
#[derive(Debug, serde::Deserialize)]
struct StepDeck {
    /// In deck order.
    slides: Vec<DeckSlide>,
    /// The file, for errors.
    #[serde(skip)]
    path: PathBuf,
}

/// A slide of a step's `deck.json`.
#[derive(Debug, serde::Deserialize)]
struct DeckSlide {
    id: String,
    /// Its layout kind, such as `essentiel/toc`.
    kind: String,
    /// Its page in the deck, from 1; 0: not rendered.
    page: u32,
}

impl StepDeck {
    /// Reads `deck.json` of step `step` in `run_dir`.
    ///
    /// # Errors
    /// `RunRecordInvalid` when it is missing, too large or malformed.
    fn load(storage: &Storage, run_dir: &Path, step: u32) -> Result<Self, ReplayError> {
        let path = step_dir(run_dir, step).join(DECK_FILE);
        let bytes =
            storage.read_limited(&path, MAX_STEP_DECK).map_err(|e| ReplayError::run_record_invalid(&path, e))?;
        Self::parse(&bytes, &path)
    }

    /// Parses `bytes`, read from `path`.
    ///
    /// # Errors
    /// `RunRecordInvalid` when they are not a deck.
    fn parse(bytes: &[u8], path: &Path) -> Result<Self, ReplayError> {
        let mut deck: Self = serde_json::from_slice(bytes).map_err(|e| ReplayError::run_record_invalid(path, e))?;
        path.clone_into(&mut deck.path);
        Ok(deck)
    }

    /// The page of slide `id`, from 1.
    ///
    /// # Errors
    /// `RunRecordInvalid` when the deck lacks it or did not render it.
    fn page(&self, id: &str) -> Result<u32, ReplayError> {
        let slide = self.slides.iter().find(|s| s.id == id);
        match slide.map(|s| s.page) {
            Some(page) if page > 0 => Ok(page),
            Some(_) => Err(ReplayError::run_record_invalid(&self.path, format!("slide {id} has no page"))),
            None => {
                Err(ReplayError::run_record_invalid(&self.path, format!("a shot shows slide {id}, not in the deck")))
            }
        }
    }
}

/// What a step's judge sees: the slides to judge and the unchanged context slides.
#[derive(Debug)]
struct StepSlides {
    slides: Vec<PageShot>,
    /// Contents and chapter slides not judged, by page.
    context: Vec<PageShot>,
    /// Contents and chapter slides left out by [`MAX_CONTEXT_SLIDES`].
    omitted: u32,
}

/// Picks what the judge sees of a step's `deck` and `shots`: the changed slides, with the
/// unchanged contents and chapter slides (by layout kind) as context; the whole deck and no
/// context for the final pass (`whole`) or a step that changed nothing.
///
/// The context keeps contents slides first, then dividers, each in deck order, up to
/// [`MAX_CONTEXT_SLIDES`]; it is listed by page.
///
/// # Errors
/// `RunRecordInvalid` when a slide to show has no shot or no page.
fn step_slides(deck: &StepDeck, shots: &[SlideShot], whole: bool) -> Result<StepSlides, ReplayError> {
    let whole = whole || !shots.iter().any(|s| s.changed);
    let page_shot = |shot: &SlideShot| -> Result<PageShot, ReplayError> {
        Ok(PageShot { page: deck.page(&shot.slide)?, file: PathBuf::from(&shot.file) })
    };
    let slides = shots.iter().filter(|s| whole || s.changed).map(page_shot).collect::<Result<Vec<_>, _>>()?;
    if whole {
        return Ok(StepSlides { slides, context: Vec::new(), omitted: 0 });
    }
    let changed: BTreeSet<&str> = shots.iter().filter(|s| s.changed).map(|s| s.slide.as_str()).collect();
    let changed = &changed;
    let unjudged =
        |kind: &'static str| deck.slides.iter().filter(move |s| s.kind == kind && !changed.contains(s.id.as_str()));
    let candidates: Vec<&DeckSlide> = unjudged(essentiel::TOC).chain(unjudged(essentiel::CHAPTER)).collect();
    let mut context = Vec::new();
    for slide in candidates.iter().take(MAX_CONTEXT_SLIDES) {
        let Some(shot) = shots.iter().find(|s| s.slide == slide.id) else {
            let message = format!("slide {} has no shot", slide.id);
            return Err(ReplayError::run_record_invalid(&deck.path, message));
        };
        context.push(page_shot(shot)?);
    }
    context.sort_by_key(|s| s.page);
    let left = candidates.len().saturating_sub(MAX_CONTEXT_SLIDES);
    let omitted = u32::try_from(left).unwrap_or(u32::MAX);
    Ok(StepSlides { slides, context, omitted })
}

/// The final renders a run whose last step is `last` is judged against: none unless it reached
/// the scenario's last step, since they show the end of the scenario.
fn final_references(scenario: &Scenario, last: u32, refs: &References) -> Vec<PathBuf> {
    if scenario.steps.last().is_some_and(|s| s.id == last) { refs.final_slides.clone() } else { Vec::new() }
}

/// Drops every verdict of `record` and its judge's name, in `run.json` first, then in each
/// step's `step.json` and `judge.json`.
///
/// # Errors
/// `Write` when a file cannot be written or deleted.
fn clear_verdicts(storage: &Storage, record: &mut RunRecord, run_dir: &Path) -> Result<(), ReplayError> {
    record.meta.judge_model = None;
    record.meta.rubric_sha256 = None;
    record.final_judged = None;
    for step in &mut record.steps {
        step.judged = None;
    }
    record.save(storage, run_dir)?;
    for step in &record.steps {
        let dir = step_dir(run_dir, step.id);
        let file = dir.join(JUDGE_FILE);
        match storage.delete(&file) {
            Err(e) if e.kind() != StorageErrorKind::NotFound => return Err(ReplayError::write(&file, e)),
            _ => {}
        }
        write_json(storage, &dir.join("step.json"), step)?;
    }
    Ok(())
}

/// One pass of the judge over `input`'s slides.
fn judge_pass(runner: &CommandJudge<'_>, input: &JudgeInput, scenario: &Scenario, samples: NonZeroU8) -> Judged {
    let count = u32::try_from(input.slides.len()).unwrap_or(u32::MAX);
    judge(runner, input, &scenario.weights, samples, count)
}

/// Prints a pass's outcome: step `step`, or the final deck for `None`.
fn print_pass(out: &mut Out<'_>, step: Option<u32>, judged: &Judged) -> std::io::Result<()> {
    let id = |key: &str| match step {
        Some(_) => format!("cli-replay-judge-step{key}"),
        None => format!("cli-replay-judge-final{key}"),
    };
    let mut args = Vec::new();
    if let Some(step) = step {
        args.push(("step", step.into()));
    }
    match judged {
        Judged::Verdict { headline, .. } => {
            args.push(("headline", format!("{headline:.2}").into()));
            out.line(&id(""), &args)
        }
        Judged::Unjudged { reason, .. } => {
            args.push(("reason", reason.clone().into()));
            out.line(&id("-unjudged"), &args)
        }
    }
}

#[cfg(test)]
#[path = "judge_cmd_tests.rs"]
mod judge_cmd_tests;
