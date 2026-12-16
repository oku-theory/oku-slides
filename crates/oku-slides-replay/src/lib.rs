//! Prompt scenario replay and judging: the scenario model, scores and errors.
//!
//! Key types: [`Scenario`] (loaded with [`Scenario::load`]) holds [`Step`]s; [`StepRange`] picks some
//! of them; [`Weights`] turn the six [`Scores`] of a [`Verdict`] into a headline; [`Judged`] is the
//! outcome of judging; an [`Answerer`] decides the [`Decision`] for each [`Ask`] of the agent; a [`RunRecord`] keeps what a
//! run of one [`AgentSpec`] did, step by step; [`ReplayError`] (with its [`ReplayErrorKind`]) is the error of every operation.

mod ask;
mod compare;
mod compare_report;
mod error;
mod html;
mod judge;
mod noise;
mod not_resumable;
mod range;
mod report;
mod run;
mod scenario;
mod scores;
mod train;
mod train_report;
mod train_resume;
mod variant;

pub use ask::{Answerer, Ask, AskKind, AskOption, Decision};
pub use compare::{CompareRow, Comparison, FulfilmentRow, FulfilmentSummary, RunSummary, compare};
pub use compare_report::render_comparison;
pub use error::{ReplayError, ReplayErrorKind};
pub use html::page;
pub use judge::{
    JudgeInput, JudgeRunner, PageShot, judge, judge_prompt, parse_verdict, rubric_sha256, unwrap_envelope,
};
pub use noise::Noise;
pub use not_resumable::{NotResumable, SetupField};
pub use range::StepRange;
pub use report::{References, StepReference, render_report};
pub use run::{
    AdoptedVersion, AgentSpec, BaseRef, CHECKPOINT_FILE, CacheTokens, CostTotal, FulfilmentStep, RUN_FILE, RunMeta,
    RunRecord, SlideShot, StepRecord, StopReason, checkpoint_for, parse_target, safe_name, start_checkpoint, step_dir,
    write_bytes, write_json,
};
pub use scenario::{AnswerRule, ChoiceDefault, Defaults, Scenario, Step, Substitute, Toggle};
pub use scores::{Judged, Scores, SlideComment, Verdict, Weights};
pub use train::{Bench, Iteration, Proposal, RangeRun, TRAIN_FILE, TrainConfig, TrainLog, optimizer_prompt, train};
pub use train_report::render_train_report;
pub use train_resume::{Resume, Resumption, TrainSetup, TrainState};
pub use variant::{VariantFiles, copy_variant, validate_variant, variant_hash};
