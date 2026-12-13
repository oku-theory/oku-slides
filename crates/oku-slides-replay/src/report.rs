//! The HTML report of one run: every step with its pictures, scores and answers.
//!
//! Everything the agent, the judge or the scenario wrote is escaped; pictures are addressed by
//! relative, sanitized names only (see `html`).

use std::collections::BTreeMap;
use std::path::PathBuf;

use crate::ask::Decision;
use oku_slides_i18n::Localizer;

use crate::html::{escape, figure, page, put, rel_url, t, tw};
use crate::run::{CacheTokens, RunRecord, SlideShot, StepRecord, StopReason};
use crate::scenario::{Scenario, Step};
use crate::scores::{Judged, Scores};

/// The scenario's reference files as copied into the run folder (`reference/…`).
#[derive(Debug, Default, Clone)]
pub struct References {
    /// The PNG renders of the whole reference deck, relative to the run folder.
    pub final_slides: Vec<PathBuf>,
    /// Each judged step's reference files.
    pub steps: BTreeMap<u32, StepReference>,
}

/// A judged step's reference files in the run folder.
#[derive(Debug, Default, Clone)]
pub struct StepReference {
    /// Its PNG files, relative to the run folder.
    pub slides: Vec<PathBuf>,
    /// The text of its other files, each under its copy's path.
    pub text: String,
}

/// The Fluent keys of the six dimensions, in the order of [`Scores::values`].
pub(crate) const DIMENSIONS: [&str; 6] = [
    "replay-report-layout-richness",
    "replay-report-widget-craft",
    "replay-report-hierarchy-polish",
    "replay-report-defects",
    "replay-report-instruction-fidelity",
    "replay-report-fact-fidelity",
];

/// The report of `run` in the language of `l`, as a complete page; `scenario` supplies the prompts,
/// `refs` the references.
#[must_use]
pub fn render_report(run: &RunRecord, scenario: &Scenario, refs: &References, l: &Localizer) -> String {
    let meta = &run.meta;
    let mut body = String::new();
    let agent = meta.agent.dir_name();
    put!(body, "<h1>{} <span class=\"muted\">{}</span></h1>\n", escape(&meta.scenario), escape(&agent));
    put!(body, "<p class=\"meta\">{}", tw(l, "replay-report-started", &[("at", &meta.started_at.to_string())]));
    if let (Some(model), Some(sha)) = (&meta.judge_model, &meta.rubric_sha256) {
        put!(body, " · {}", tw(l, "replay-report-judge", &[("model", model), ("rubric", sha)]));
    } else {
        put!(body, " · {}", t(l, "replay-report-not-judged"));
    }
    body.push_str("</p>\n");
    if let Some(base) = &meta.base {
        let step = meta.start_step.to_string();
        let run_dir = base.run.display().to_string();
        let args =
            [("step", step.as_str()), ("checkpoint", base.checkpoint_sha256.as_str()), ("run", run_dir.as_str())];
        put!(body, "<p class=\"banner\">{}</p>\n", tw(l, "replay-report-resumed", &args));
    }
    totals(&mut body, run, l);
    for done in &run.steps {
        step_section(&mut body, done, scenario.steps.iter().find(|s| s.id == done.id), refs, l);
    }
    final_section(&mut body, run, refs, l);
    page(&format!("{} - {agent}", meta.scenario), &body, l)
}

fn totals(body: &mut String, run: &RunRecord, l: &Localizer) {
    let cost = run.cost();
    let seconds = run.steps.iter().fold(0_u64, |sum, s| sum.saturating_add(s.duration_ms)) / 1000;
    put!(body, "<section><h2>{}</h2>\n<p>", t(l, "replay-report-totals"));
    put!(body, "{}", tw(l, "replay-report-cost", &[("cost", &format!("{:.4}", cost.known_usd))]));
    if cost.unknown_turns > 0 {
        put!(body, " ({})", tw(l, "replay-report-unknown-turns", &[("unknown", &cost.unknown_turns.to_string())]));
    }
    let args = [("seconds", seconds.to_string()), ("flagged", run.flagged().to_string())];
    let args: Vec<(&str, &str)> = args.iter().map(|(k, v)| (*k, v.as_str())).collect();
    put!(body, " · {}", tw(l, "replay-report-duration-flagged", &args));
    if let Some(share) = cache_percent(run.cache()) {
        put!(body, " · {}", tw(l, "replay-report-cache", &[("share", &share)]));
    }
    body.push_str("</p></section>\n");
}

/// The cache read share of `cache` in percent, to a tenth; `None` when unknown or without input.
pub(crate) fn cache_percent(cache: Option<CacheTokens>) -> Option<String> {
    cache?.read_share().map(|share| format!("{:.1}", share * 100.0))
}

fn step_section(body: &mut String, done: &StepRecord, step: Option<&Step>, refs: &References, l: &Localizer) {
    put!(
        body,
        "<section class=\"step\" id=\"step-{0}\">\n<h2>{1}",
        done.id,
        tw(l, "replay-report-step", &[("id", &done.id.to_string())])
    );
    if done.skipped {
        put!(body, " <span class=\"badge skipped\">{}</span>", t(l, "replay-report-skipped"));
    }
    if done.manual_edit {
        put!(body, " <span class=\"badge manual\">{}</span>", t(l, "replay-report-manual-edit"));
    }
    body.push_str("</h2>\n");
    if let Some(step) = step {
        put!(body, "<p class=\"prompt\">{}</p>\n", escape(&step.prompt));
        if !step.note.is_empty() {
            put!(body, "<p class=\"muted\">{}</p>\n", escape(&step.note));
        }
    } else {
        put!(body, "<p class=\"muted\">{}</p>\n", t(l, "replay-report-step-unknown"));
    }
    if let Some(reference) = refs.steps.get(&done.id) {
        if !reference.text.is_empty() {
            put!(
                body,
                "<details><summary>{}</summary><pre>{}</pre></details>\n",
                t(l, "replay-report-reference-text"),
                escape(&reference.text)
            );
        }
        let title = t(l, "replay-report-reference");
        shots_row(body, &title, reference.slides.iter().map(|p| (None, rel_url(p, false), false)), l);
    }
    if !done.substitutions.is_empty() {
        put!(body, "<h3>{}</h3>\n<ul>\n", t(l, "replay-report-substitutions"));
        for s in &done.substitutions {
            put!(body, "<li>{}</li>\n", escape(s));
        }
        body.push_str("</ul>\n");
    }
    if !done.shots.is_empty() {
        shots_row(body, &t(l, "replay-report-slides"), done.shots.iter().map(shot_figure), l);
    }
    match &done.judged {
        Some(judged) => {
            put!(body, "<h3>{}</h3>\n", t(l, "replay-report-judge-title"));
            judged_block(body, judged, l);
        }
        None if done.skipped => {}
        None => put!(body, "<p class=\"muted\">{}</p>\n", t(l, "replay-report-not-judged")),
    }
    answers(body, &done.answers, l);
    for w in &done.warnings {
        put!(body, "<p class=\"warning\">{}</p>\n", tw(l, "replay-report-warning", &[("text", w)]));
    }
    if let Some(counts) = &done.lint {
        put!(body, "<p class=\"muted\">{}</p>\n", lint_line(counts, done.lint_blocking, l));
    }
    if !matches!(done.stop, StopReason::EndTurn) && !done.skipped {
        let reason = format!("{:?}", done.stop);
        put!(body, "<p class=\"muted\">{}</p>\n", tw(l, "replay-report-stopped", &[("reason", &reason)]));
    }
    if let Some(error) = &done.error {
        put!(body, "<p class=\"error\">{}</p>\n", tw(l, "replay-report-error", &[("text", error)]));
    }
    let seconds = format!("{:.1}", duration_s(done.duration_ms));
    put!(body, "<p class=\"muted\">{}", tw(l, "replay-report-seconds", &[("seconds", &seconds)]));
    if let Some(share) = cache_percent(done.cache) {
        put!(body, " · {}", tw(l, "replay-report-cache", &[("share", &share)]));
    }
    body.push_str("</p>\n</section>\n");
}

/// A step's slide lint counts in one line (HTML): the rules with findings, by their key, and
/// how many block when the run recorded it.
pub(crate) fn lint_line(counts: &BTreeMap<String, u32>, blocking: Option<u32>, l: &Localizer) -> String {
    let found: Vec<String> = counts.iter().filter(|(_, n)| **n > 0).map(|(k, n)| format!("{k} {n}")).collect();
    let total: u32 = counts.values().fold(0, |sum, n| sum.saturating_add(*n));
    let mut line = l.tr_with("replay-report-lint", &[("total", total.into()), ("counts", found.join(", ").into())]);
    if let Some(errors) = blocking.filter(|n| *n > 0) {
        let blocking = l.tr_with("replay-report-lint-blocking", &[("errors", errors.into())]);
        line = format!("{line} ({blocking})");
    }
    escape(&line)
}

#[expect(clippy::cast_precision_loss, reason = "a duration shown to a tenth of a second")]
fn duration_s(ms: u64) -> f64 {
    ms as f64 / 1000.0
}

/// The `(caption, src, changed)` of a slide shot's figure.
pub(crate) fn shot_figure(shot: &SlideShot) -> (Option<String>, Option<String>, bool) {
    (Some(shot.slide.clone()), rel_url(std::path::Path::new(&shot.file), false), shot.changed)
}

/// A titled row of figures given as `(caption, src, changed)`; a missing caption is the file's number.
/// `title` is HTML.
pub(crate) fn shots_row(
    body: &mut String,
    title: &str,
    figures: impl Iterator<Item = (Option<String>, Option<String>, bool)>,
    l: &Localizer,
) {
    let figures: Vec<String> = figures
        .enumerate()
        .map(|(i, (caption, src, changed))| {
            figure(src.as_deref(), &caption.unwrap_or_else(|| format!("#{}", i + 1)), changed, l)
        })
        .collect();
    if figures.is_empty() {
        return;
    }
    put!(body, "<h3>{title}</h3>\n<div class=\"shots\">{}</div>\n", figures.concat());
}

/// The agent's answers, the defaulted ones marked.
pub(crate) fn answers(body: &mut String, answers: &[Decision], l: &Localizer) {
    if answers.is_empty() {
        return;
    }
    put!(body, "<h3>{}</h3>\n", t(l, "replay-report-answers"));
    for a in answers {
        let (class, mark) = if a.flagged {
            ("answer flagged", format!("{} ", t(l, "replay-report-flagged")))
        } else {
            ("answer", String::new())
        };
        put!(body, "<p class=\"{class}\">{mark}{}: {}</p>\n", escape(&a.action), escape(&a.summary));
    }
}

/// A table of the six scores.
pub(crate) fn score_table(body: &mut String, scores: &Scores, l: &Localizer) {
    body.push_str("<table><tr>");
    for key in DIMENSIONS {
        put!(body, "<th>{}</th>", t(l, key));
    }
    body.push_str("</tr><tr>");
    for v in scores.values() {
        put!(body, "<td>{v:.2}</td>");
    }
    body.push_str("</tr></table>\n");
}

/// The judge's outcome: headline, scores, and each sample's summary and slide comments.
pub(crate) fn judged_block(body: &mut String, judged: &Judged, l: &Localizer) {
    match judged {
        Judged::Verdict { samples, mean, headline, spread, .. } => {
            let args = [
                ("headline", format!("{headline:.2}")),
                ("spread", format!("{spread:.2}")),
                ("samples", samples.len().to_string()),
            ];
            let args: Vec<(&str, &str)> = args.iter().map(|(k, v)| (*k, v.as_str())).collect();
            put!(body, "<p>{}</p>\n", tw(l, "replay-report-verdict", &args));
            score_table(body, mean, l);
            for (i, sample) in samples.iter().enumerate() {
                if samples.len() > 1 {
                    put!(body, "<h3>{}</h3>\n", tw(l, "replay-report-sample", &[("n", &(i + 1).to_string())]));
                }
                put!(body, "<p>{}</p>\n<ul>\n", escape(&sample.summary));
                for c in &sample.per_slide {
                    let args = [("slide", c.slide.to_string()), ("comment", c.comment.clone())];
                    let args: Vec<(&str, &str)> = args.iter().map(|(k, v)| (*k, v.as_str())).collect();
                    put!(body, "<li>{}</li>\n", tw(l, "replay-report-slide-comment", &args));
                }
                body.push_str("</ul>\n");
            }
        }
        Judged::Unjudged { raw, reason } => {
            put!(body, "<p class=\"error\">{}</p>\n", tw(l, "replay-report-unjudged", &[("reason", reason)]));
            if !raw.is_empty() {
                put!(
                    body,
                    "<details><summary>{}</summary><pre>{}</pre></details>\n",
                    t(l, "replay-report-raw-output"),
                    escape(raw)
                );
            }
        }
    }
}

fn final_section(body: &mut String, run: &RunRecord, refs: &References, l: &Localizer) {
    put!(body, "<section id=\"final\">\n<h2>{}</h2>\n<div class=\"columns\"><div>\n", t(l, "replay-report-final-deck"));
    if let Some(last) = run.steps.last() {
        let shots =
            last.shots.iter().map(|s| (Some(s.slide.clone()), rel_url(std::path::Path::new(&s.file), false), false));
        shots_row(body, &t(l, "replay-report-deck"), shots, l);
    }
    body.push_str("</div><div>\n");
    let title = t(l, "replay-report-reference");
    shots_row(body, &title, refs.final_slides.iter().map(|p| (None, rel_url(p, false), false)), l);
    body.push_str("</div></div>\n");
    if let Some(judged) = &run.final_judged {
        judged_block(body, judged, l);
    } else {
        put!(body, "<p class=\"muted\">{}</p>\n", t(l, "replay-report-not-judged"));
    }
    body.push_str("</section>\n");
}

#[cfg(test)]
#[path = "report_tests.rs"]
mod report_tests;
