//! The scenario model and its loader.
//!
//! Files are read through `Storage`. The one `std::fs` use is `canonicalize`, because `Storage`
//! cannot resolve symlinks: it is how a path that leaves the scenario folder is caught.

use std::path::{Component, Path, PathBuf};

use oku_slides_platform::storage::{Storage, StorageErrorKind};
use serde::{Deserialize, Serialize};

use crate::error::{
    EmptyScenarioSnafu, MissingFileSnafu, PathOutsideScenarioSnafu, ReadSnafu, ReplayError, TomlSnafu,
    UnsortedStepsSnafu, path_text, step_label,
};
use crate::range::StepRange;
use crate::scores::Weights;

/// Largest scenario file read.
const MAX_SCENARIO_BYTES: u64 = 1024 * 1024;

/// How an unanswered confirmation is decided.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Toggle {
    /// Accept (confirm) or allow (permission).
    #[default]
    #[serde(alias = "allow")]
    Accept,
    /// Refuse (confirm) or reject (permission).
    #[serde(alias = "reject")]
    Refuse,
}

/// What to do with a choice ask no rule answers.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChoiceDefault {
    /// Pick the first option and flag the step.
    #[default]
    Flag,
    /// Fail the step.
    Fail,
}

/// The `[defaults]` table.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Defaults {
    /// Unanswered confirmations: `accept` (default) or `refuse`.
    pub confirm: Toggle,
    /// Unanswered choices: `flag` (default) or `fail`.
    pub choice: ChoiceDefault,
    /// Unanswered permission asks: `allow` (default) or `reject`.
    pub permission: Toggle,
}

/// A rule answering an ask of the agent.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AnswerRule {
    /// What the ask must contain (or a kind keyword).
    #[serde(rename = "match")]
    pub pattern: String,
    /// The option to pick.
    #[serde(default)]
    pub choice: Option<String>,
    /// The confirmation to give.
    #[serde(default)]
    pub confirm: Option<bool>,
    /// The text to answer.
    #[serde(default)]
    pub text: Option<String>,
}

/// A file offered to the agent in place of an attachment named `target`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Substitute {
    /// The attachment name replaced.
    pub target: String,
    /// The file offered, resolved inside the scenario folder.
    pub file: PathBuf,
}

/// One prompt of the scenario.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Step {
    /// Step id, strictly increasing.
    pub id: u32,
    /// The prompt sent to the agent.
    pub prompt: String,
    /// Attachments, resolved inside the scenario folder.
    pub attachments: Vec<PathBuf>,
    /// Reference renders, resolved inside the scenario folder.
    pub reference: Vec<PathBuf>,
    /// A note shown in reports.
    pub note: String,
    /// What the result should show, for the judge.
    pub expect: Vec<String>,
    /// Rules answering the agent's asks.
    pub answers: Vec<AnswerRule>,
    /// Files substituted for attachments.
    pub substitute: Vec<Substitute>,
    /// Whether to judge this step (`None`: the run's default).
    pub judge: Option<bool>,
    /// Skip the step.
    pub skip: bool,
    /// The reference deck was edited by hand before this step; shown in reports.
    pub manual_edit: bool,
}

/// A prompt scenario.
#[derive(Debug, Clone, PartialEq)]
pub struct Scenario {
    /// Name shown in reports.
    pub name: String,
    /// UI locale of the run.
    pub locale: Option<String>,
    /// Theme of the starting deck.
    pub theme: Option<String>,
    /// Folder of the reference deck, resolved inside the scenario folder.
    pub reference_dir: Option<PathBuf>,
    /// The `[defaults]` table.
    pub defaults: Defaults,
    /// The `[weights]` table.
    pub weights: Weights,
    /// The steps, in order.
    pub steps: Vec<Step>,
    /// The scenario folder, canonical.
    pub dir: PathBuf,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawScenario {
    name: String,
    #[serde(default)]
    locale: Option<String>,
    #[serde(default)]
    theme: Option<String>,
    #[serde(default)]
    reference_dir: Option<String>,
    #[serde(default)]
    defaults: Defaults,
    #[serde(default)]
    weights: Weights,
    #[serde(default)]
    steps: Vec<RawStep>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawStep {
    id: u32,
    prompt: String,
    #[serde(default)]
    attachments: Vec<String>,
    #[serde(default)]
    reference: Vec<String>,
    #[serde(default)]
    note: String,
    #[serde(default)]
    expect: Vec<String>,
    #[serde(default)]
    answers: Vec<AnswerRule>,
    #[serde(default)]
    substitute: Vec<RawSubstitute>,
    #[serde(default)]
    judge: Option<bool>,
    #[serde(default)]
    skip: bool,
    #[serde(default)]
    manual_edit: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawSubstitute {
    #[serde(rename = "for")]
    target: String,
    file: String,
}

impl Scenario {
    /// Loads and validates the scenario at `path`.
    ///
    /// # Errors
    /// Unreadable or oversized file, invalid TOML or unknown key, no step, step ids not strictly
    /// increasing, invalid weights, a path that does not exist or leaves the scenario folder.
    pub fn load(storage: &Storage, path: &Path) -> Result<Self, ReplayError> {
        let shown = path_text(path);
        let bytes = storage.read_limited(path, MAX_SCENARIO_BYTES).map_err(|e| {
            let message = match e.kind() {
                StorageErrorKind::TooLarge => format!("larger than {MAX_SCENARIO_BYTES} bytes"),
                _ => e.to_string(),
            };
            ReplayError::from(ReadSnafu { path: shown.clone(), message }.build())
        })?;
        let text = String::from_utf8(bytes)
            .map_err(|e| ReplayError::from(ReadSnafu { path: shown.clone(), message: e.to_string() }.build()))?;
        let raw: RawScenario = toml_edit::de::from_str(&text)
            .map_err(|e| ReplayError::from(TomlSnafu { path: shown.clone(), message: e.to_string() }.build()))?;
        if raw.steps.is_empty() {
            return EmptyScenarioSnafu { path: shown }.fail().map_err(ReplayError::from);
        }
        raw.weights.validate()?;
        let folder = path.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."));
        let dir = std::fs::canonicalize(folder)
            .map_err(|e| ReplayError::from(ReadSnafu { path: path_text(folder), message: e.to_string() }.build()))?;

        let mut steps = Vec::with_capacity(raw.steps.len());
        let mut previous: Option<u32> = None;
        for step in raw.steps {
            if previous.is_some_and(|p| step.id <= p) {
                return UnsortedStepsSnafu { step: step.id }.fail().map_err(ReplayError::from);
            }
            previous = Some(step.id);
            steps.push(resolve_step(&dir, step)?);
        }
        let reference_dir = raw.reference_dir.map(|p| resolve(&dir, None, &p)).transpose()?;
        Ok(Self {
            name: raw.name,
            locale: raw.locale,
            theme: raw.theme,
            reference_dir,
            defaults: raw.defaults,
            weights: raw.weights,
            steps,
            dir,
        })
    }

    /// The steps whose id is in `range` (all of them for `None`), in order. Never materializes the range.
    #[must_use]
    pub fn steps_in(&self, range: Option<&StepRange>) -> Vec<&Step> {
        self.steps.iter().filter(|s| range.is_none_or(|r| r.contains(s.id))).collect()
    }
}

fn resolve_step(dir: &Path, raw: RawStep) -> Result<Step, ReplayError> {
    let id = Some(raw.id);
    let all = |list: &[String]| list.iter().map(|p| resolve(dir, id, p)).collect::<Result<Vec<_>, _>>();
    let substitute = raw
        .substitute
        .into_iter()
        .map(|s| Ok(Substitute { target: s.target, file: resolve(dir, id, &s.file)? }))
        .collect::<Result<Vec<_>, ReplayError>>()?;
    Ok(Step {
        id: raw.id,
        attachments: all(&raw.attachments)?,
        reference: all(&raw.reference)?,
        prompt: raw.prompt,
        note: raw.note,
        expect: raw.expect,
        answers: raw.answers,
        substitute,
        judge: raw.judge,
        skip: raw.skip,
        manual_edit: raw.manual_edit,
    })
}

/// `rel` against `dir`: relative, without `..`, existing, and still inside `dir` once symlinks are resolved.
fn resolve(dir: &Path, step: Option<u32>, rel: &str) -> Result<PathBuf, ReplayError> {
    let outside =
        || -> ReplayError { ReplayError::from(PathOutsideScenarioSnafu { step: step_label(step), path: rel }.build()) };
    let relative = Path::new(rel);
    if relative.components().any(|c| !matches!(c, Component::Normal(_) | Component::CurDir)) {
        return Err(outside());
    }
    let joined = dir.join(relative);
    let canonical = std::fs::canonicalize(&joined).map_err(|e| -> ReplayError {
        if e.kind() == std::io::ErrorKind::NotFound {
            ReplayError::from(MissingFileSnafu { step: step_label(step), path: rel }.build())
        } else {
            ReplayError::from(ReadSnafu { path: path_text(&joined), message: e.to_string() }.build())
        }
    })?;
    if canonical.starts_with(dir) { Ok(canonical) } else { Err(outside()) }
}

#[cfg(test)]
#[path = "scenario_tests.rs"]
mod scenario_tests;
