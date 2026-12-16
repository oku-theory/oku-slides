//! `[agent]` settings: the offered ACP agents and the two targets a turn can go to.

use std::collections::BTreeMap;
use std::fmt;

use serde::Deserialize;
use serde::de::IgnoredAny;
use snafu::{Backtrace, Snafu};

/// Which side of the router a target is: the config key that names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Side {
    /// `agent.simple`.
    Simple,
    /// `agent.complex`.
    Complex,
    /// `agent.fulfilment_judge`.
    FulfilmentJudge,
}

impl Side {
    /// The config key.
    fn key(self) -> &'static str {
        match self {
            Self::Simple => "simple",
            Self::Complex => "complex",
            Self::FulfilmentJudge => "fulfilment_judge",
        }
    }
}

/// Where a turn runs: an agent preset and, optionally, the model asked of its sessions.
///
/// Written `preset` or `preset:model` in `config.toml`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target {
    /// Key of an `[agent.presets]` entry.
    pub preset: String,
    /// A value of the agent's `model` option; absent: the agent's default.
    pub model: Option<String>,
}

impl Target {
    /// A target of `preset`, with `model` if one is asked.
    pub fn new(preset: impl Into<String>, model: Option<String>) -> Self {
        Self { preset: preset.into(), model }
    }

    /// Reads `preset` or `preset:model`, split at the first `:`: the model may hold `/` and `:`.
    ///
    /// `None` if the preset or, once a `:` is there, the model is empty.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let (preset, model) = match text.split_once(':') {
            Some((preset, model)) => (preset, Some(model)),
            None => (text, None),
        };
        if preset.is_empty() || model.is_some_and(str::is_empty) {
            return None;
        }
        Some(Self::new(preset, model.map(str::to_owned)))
    }
}

impl fmt::Display for Target {
    /// The text [`Target::parse`] reads back.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.model {
            Some(model) => write!(f, "{}:{model}", self.preset),
            None => f.write_str(&self.preset),
        }
    }
}

/// The router threshold of settings built in code; `config.default.toml` holds the same value.
const DEFAULT_ROUTER_THRESHOLD: f32 = 0.168;

/// The offered ACP agents, the two targets a turn is sent to and the optional fulfilment judge.
///
/// Every target always names a preset: every constructor and setter checks it, and so does
/// loading (`[agent]` keeps its TOML shape: `simple`, `complex`, `fulfilment_judge` and
/// `presets.ID`). A judge target also names a preset that declares a `confine`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(try_from = "RawAgentSettings")]
pub struct AgentSettings {
    /// Where the turns the router finds simple go.
    simple: Target,
    /// Where the other turns go: the only target while both are equal.
    complex: Target,
    /// The preset `complex` names, kept to read it without a lookup that could miss.
    complex_preset: AgentPreset,
    /// Where the fulfilment judge runs; absent: no judge.
    fulfilment_judge: Option<Target>,
    /// Every offered preset, by id.
    presets: BTreeMap<String, AgentPreset>,
    /// A turn whose probability of being simple is above this goes to `simple`; in (0, 1).
    router_threshold: f32,
}

/// `[agent]` as written in TOML, checked into an [`AgentSettings`].
#[derive(Deserialize)]
pub(super) struct RawAgentSettings {
    /// The simple target, `preset` or `preset:model`.
    simple: String,
    /// The complex target, `preset` or `preset:model`.
    complex: String,
    /// The router's simple-probability threshold.
    router_threshold: f32,
    /// The fulfilment judge target, `preset` or `preset:model`; empty or absent: off.
    #[serde(default)]
    fulfilment_judge: String,
    /// The offered agents, by id.
    presets: BTreeMap<String, RawPreset>,
    /// Removed `selected` key: only noticed, to say it is ignored.
    #[serde(default)]
    selected: Option<IgnoredAny>,
}

/// A preset as written in TOML.
#[derive(Deserialize)]
struct RawPreset {
    name: String,
    #[serde(default)]
    command: String,
    #[serde(default)]
    args: Vec<String>,
    /// How the host can confine this agent's sessions; absent: it cannot.
    #[serde(default)]
    confine: Option<Confinement>,
    /// Removed `model` key: only noticed, to say it is ignored.
    #[serde(default)]
    model: Option<IgnoredAny>,
}

impl RawAgentSettings {
    /// Logs the removed keys a `config.toml` still holds: they are ignored, never refused.
    pub(super) fn warn_removed_keys(&self) {
        if self.selected.is_some() {
            tracing::warn!("agent.selected is ignored: set agent.simple and agent.complex instead");
        }
        for (id, preset) in &self.presets {
            if preset.model.is_some() {
                tracing::warn!(preset = %id, "agent.presets.<id>.model is ignored: write the model in the target, `preset:model`");
            }
        }
    }

    /// Checks the raw shape, as [`AgentSettings::new`] does.
    pub(super) fn check(self) -> Result<AgentSettings, AgentSettingsError> {
        let simple = parse_target(Side::Simple, &self.simple)?;
        let complex = parse_target(Side::Complex, &self.complex)?;
        let judge = if self.fulfilment_judge.is_empty() {
            None
        } else {
            Some(parse_target(Side::FulfilmentJudge, &self.fulfilment_judge)?)
        };
        let presets = self
            .presets
            .into_iter()
            .map(|(id, p)| {
                let preset = AgentPreset::new(p.name, p.command, p.args);
                (id, if let Some(confine) = p.confine { preset.with_confine(confine) } else { preset })
            })
            .collect();
        let mut settings = AgentSettings::new(simple, complex, judge, presets)?;
        settings.set_router_threshold(self.router_threshold)?;
        Ok(settings)
    }
}

/// The target `text` writes, or the malformed refusal naming `side`.
fn parse_target(side: Side, text: &str) -> Result<Target, AgentSettingsError> {
    Target::parse(text).ok_or_else(|| TargetMalformedSnafu { side, target: text }.build().into())
}

impl TryFrom<RawAgentSettings> for AgentSettings {
    type Error = AgentSettingsError;

    fn try_from(raw: RawAgentSettings) -> Result<Self, Self::Error> {
        raw.check()
    }
}

/// Agent settings that would break their invariant.
///
/// [`oku_slides_i18n::Localize`] translates it for tools and tests that edit settings; a load
/// error keeps the English `Display` text inside [`super::ConfigError`].
#[derive(Debug, Snafu)]
pub struct AgentSettingsError(AgentSettingsInner);

/// The reasons behind an [`AgentSettingsError`].
#[derive(Debug, Snafu)]
enum AgentSettingsInner {
    /// A target names no preset.
    #[snafu(display("agent.{} = {target:?} names no [agent.presets] entry (known: {})", side.key(), known.join(", ")))]
    TargetUnknownPreset { side: Side, target: String, known: Vec<String>, backtrace: Backtrace },
    /// A target has an empty preset or an empty model.
    #[snafu(display("agent.{} = {target:?} must be `preset` or `preset:model`, neither part empty", side.key()))]
    TargetMalformed { side: Side, target: String, backtrace: Backtrace },
    /// The router threshold is not strictly between 0 and 1.
    #[snafu(display("agent.router_threshold = {value} must be strictly between 0 and 1"))]
    RouterThresholdOutOfRange { value: f32, backtrace: Backtrace },
    /// A preset has an empty `command`.
    #[snafu(display("[agent.presets.{id}] needs a command"))]
    PresetLaunch { id: String, backtrace: Backtrace },
    /// The fulfilment judge names a preset that declares no `confine`.
    #[snafu(display(
        "agent.fulfilment_judge needs an [agent.presets] entry that declares `confine`: the host can switch tools off only for a declared adapter"
    ))]
    FulfilmentJudgeUnconfined { backtrace: Backtrace },
}

impl oku_slides_i18n::Localize for AgentSettingsError {
    fn localize(&self, l: &oku_slides_i18n::Localizer) -> String {
        match &self.0 {
            AgentSettingsInner::TargetUnknownPreset { side, target, known, .. } => l.tr_with(
                "agent-settings-target-unknown-preset",
                &[("side", side.key().into()), ("target", target.as_str().into()), ("known", known.join(", ").into())],
            ),
            AgentSettingsInner::TargetMalformed { side, target, .. } => l.tr_with(
                "agent-settings-target-malformed",
                &[("side", side.key().into()), ("target", target.as_str().into())],
            ),
            AgentSettingsInner::RouterThresholdOutOfRange { value, .. } => {
                l.tr_with("agent-settings-router-threshold-out-of-range", &[("value", value.to_string().into())])
            }
            AgentSettingsInner::PresetLaunch { id, .. } => {
                l.tr_with("agent-settings-preset-launch", &[("id", id.as_str().into())])
            }
            AgentSettingsInner::FulfilmentJudgeUnconfined { .. } => l.tr("agent-settings-fulfilment-judge-unconfined"),
        }
    }
}

/// A way the host can confine an agent's sessions (switch its tools off) for a judge.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Confinement {
    /// The Claude Code ACP adapter: no tools, no setting sources.
    ClaudeCode,
}

/// An offered agent: its display name and how to launch it.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct AgentPreset {
    /// Proper name shown as is (not translated).
    pub name: String,
    /// Launched program (looked up in `PATH`); a preset without one is refused.
    pub command: String,
    /// Program arguments.
    pub args: Vec<String>,
    /// The confinement the host knows for this agent; absent: none.
    confine: Option<Confinement>,
}

impl AgentPreset {
    /// An offered agent launched by a program (tests, tools), with no confinement declared.
    pub fn new(name: impl Into<String>, command: impl Into<String>, args: Vec<String>) -> Self {
        Self { name: name.into(), command: command.into(), args, confine: None }
    }

    /// This preset, declaring `confine`.
    #[must_use]
    pub fn with_confine(mut self, confine: Confinement) -> Self {
        self.confine = Some(confine);
        self
    }

    /// The confinement this preset declares: only a declared adapter can have its tools switched off.
    #[must_use]
    pub fn confine(&self) -> Option<Confinement> {
        self.confine
    }
}

impl AgentSettings {
    /// Agent settings sending turns to `simple` or `complex`, among `presets`, with an optional
    /// fulfilment judge.
    ///
    /// With [`Self::set_targets`], [`Self::set_fulfilment_judge`] and [`Self::insert_preset`], the
    /// checked way for tools and tests to edit agent settings.
    ///
    /// # Errors
    ///
    /// If a preset has an empty `command`, if a target names no preset, or if the judge names a
    /// preset that declares no `confine`.
    pub fn new(
        simple: Target,
        complex: Target,
        fulfilment_judge: Option<Target>,
        presets: BTreeMap<String, AgentPreset>,
    ) -> Result<Self, AgentSettingsError> {
        for (id, preset) in &presets {
            check_launch(id, preset)?;
        }
        check_known(Side::Simple, &simple, &presets)?;
        let complex_preset = check_known(Side::Complex, &complex, &presets)?;
        if let Some(judge) = &fulfilment_judge {
            check_judge(judge, &presets)?;
        }
        Ok(Self {
            simple,
            complex,
            complex_preset,
            fulfilment_judge,
            presets,
            router_threshold: DEFAULT_ROUTER_THRESHOLD,
        })
    }

    /// Where the turns the router finds simple go.
    #[must_use]
    pub fn simple(&self) -> &Target {
        &self.simple
    }

    /// Where the other turns go: the only target while both are equal.
    #[must_use]
    pub fn complex(&self) -> &Target {
        &self.complex
    }

    /// The preset the complex target names.
    #[must_use]
    pub fn complex_preset(&self) -> &AgentPreset {
        &self.complex_preset
    }

    /// Whether turns are routed: the two targets differ.
    #[must_use]
    pub fn routed(&self) -> bool {
        self.simple != self.complex
    }

    /// The simple-probability above which the router sends a turn to the simple target.
    #[must_use]
    pub fn router_threshold(&self) -> f32 {
        self.router_threshold
    }

    /// Sets the router threshold.
    ///
    /// # Errors
    ///
    /// If `value` is not strictly between 0 and 1 (NaN included); it is then unchanged.
    pub fn set_router_threshold(&mut self, value: f32) -> Result<(), AgentSettingsError> {
        if !(value > 0.0 && value < 1.0) {
            return Err(RouterThresholdOutOfRangeSnafu { value }.build().into());
        }
        self.router_threshold = value;
        Ok(())
    }

    /// Where the fulfilment judge runs; `None`: no judge (the default).
    #[must_use]
    pub fn fulfilment_judge(&self) -> Option<&Target> {
        self.fulfilment_judge.as_ref()
    }

    /// Sets, or with `None` clears, the fulfilment judge.
    ///
    /// A checked edit, like [`Self::new`].
    ///
    /// # Errors
    ///
    /// If the target names no preset, or one that declares no `confine`; the judge is then unchanged.
    pub fn set_fulfilment_judge(&mut self, target: Option<Target>) -> Result<(), AgentSettingsError> {
        if let Some(target) = &target {
            check_judge(target, &self.presets)?;
        }
        self.fulfilment_judge = target;
        Ok(())
    }

    /// The preset `id`, if offered.
    #[must_use]
    pub fn preset(&self, id: &str) -> Option<&AgentPreset> {
        self.presets.get(id)
    }

    /// Every offered preset with its id, in id order (the display order).
    pub fn presets(&self) -> impl Iterator<Item = (&str, &AgentPreset)> {
        self.presets.iter().map(|(id, p)| (id.as_str(), p))
    }

    /// Sends turns to `simple` or `complex`.
    ///
    /// A checked edit, like [`Self::new`] and [`Self::insert_preset`].
    ///
    /// # Errors
    ///
    /// If a target names no preset; the targets are then unchanged.
    pub fn set_targets(&mut self, simple: Target, complex: Target) -> Result<(), AgentSettingsError> {
        check_known(Side::Simple, &simple, &self.presets)?;
        self.complex_preset = check_known(Side::Complex, &complex, &self.presets)?;
        (self.simple, self.complex) = (simple, complex);
        Ok(())
    }

    /// Adds the preset `id`, or replaces it (a target's included).
    ///
    /// A checked edit, like [`Self::new`] and [`Self::set_targets`].
    ///
    /// # Errors
    ///
    /// If `preset` has an empty `command`, or declares no `confine` while the fulfilment judge
    /// names it; nothing changes then.
    pub fn insert_preset(&mut self, id: impl Into<String>, preset: AgentPreset) -> Result<(), AgentSettingsError> {
        let id = id.into();
        check_launch(&id, &preset)?;
        if preset.confine.is_none() && self.fulfilment_judge.as_ref().is_some_and(|judge| judge.preset == id) {
            return Err(FulfilmentJudgeUnconfinedSnafu.build().into());
        }
        if id == self.complex.preset {
            self.complex_preset = preset.clone();
        }
        self.presets.insert(id, preset);
        Ok(())
    }
}

/// Checks that `target` names a preset of `presets`, and gives it.
fn check_known(
    side: Side,
    target: &Target,
    presets: &BTreeMap<String, AgentPreset>,
) -> Result<AgentPreset, AgentSettingsError> {
    presets.get(&target.preset).cloned().ok_or_else(|| {
        let known: Vec<String> = presets.keys().cloned().collect();
        TargetUnknownPresetSnafu { side, target: target.to_string(), known }.build().into()
    })
}

/// Checks that the judge `target` names a preset of `presets` that declares a `confine`.
fn check_judge(target: &Target, presets: &BTreeMap<String, AgentPreset>) -> Result<(), AgentSettingsError> {
    if check_known(Side::FulfilmentJudge, target, presets)?.confine.is_none() {
        return Err(FulfilmentJudgeUnconfinedSnafu.build().into());
    }
    Ok(())
}

/// Checks that `preset` has a command to launch.
fn check_launch(id: &str, preset: &AgentPreset) -> Result<(), AgentSettingsError> {
    if preset.command.is_empty() {
        return Err(PresetLaunchSnafu { id }.build().into());
    }
    Ok(())
}

#[cfg(test)]
#[path = "config_agent_tests.rs"]
mod config_agent_tests;
