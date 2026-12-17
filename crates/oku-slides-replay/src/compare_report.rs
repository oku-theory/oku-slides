//! The HTML page comparing runs: a headline table with deltas, then each step and the final decks side by side.

use std::path::Path;

use crate::compare::{Comparison, RunSummary};
use oku_slides_i18n::Localizer;

use crate::html::{escape, figure, page, put, rel_url, t, tw};
use crate::report::{DIMENSIONS, answers, cache_percent, judged_block, lint_line};
use crate::run::{RunRecord, SlideShot};

/// The comparison `c` of `runs` (in the same order), as a complete page in the language of `l`.
///
/// Pictures are addressed from each [`RunSummary::dir`], which must be relative to the folder the
/// page is written in (`..` allowed); a slide file name that is not a plain relative name gives no
/// picture, not a wrong one.
#[must_use]
pub fn render_comparison(c: &Comparison, runs: &[RunRecord], l: &Localizer) -> String {
    let scenario = runs.first().map_or("", |r| r.meta.scenario.as_str());
    let mut body = String::new();
    put!(body, "<h1>{} <span class=\"muted\">{}</span></h1>\n", t(l, "replay-report-comparison"), escape(scenario));
    headline_table(&mut body, c, l);
    fulfilment_lines(&mut body, c, l);
    for (id, headlines) in &c.per_step {
        let title = tw(l, "replay-report-step", &[("id", &id.to_string())]);
        put!(body, "<section class=\"step\" id=\"step-{id}\">\n<h2>{title}</h2>\n<div class=\"columns\">\n");
        let deltas = c.per_step_delta.get(id);
        for (i, (summary, run)) in c.runs.iter().zip(runs).enumerate() {
            body.push_str("<div>\n");
            put!(body, "<h3>{}</h3>\n", escape(&summary.agent.dir_name()));
            let delta = deltas.and_then(|d| d.get(i)).copied().flatten();
            put!(
                body,
                "<p>{} {} {}</p>\n",
                t(l, "replay-report-col-headline"),
                number(headlines.get(i).copied().flatten()),
                delta_span(delta)
            );
            if let Some(step) = run.steps.iter().find(|s| s.id == *id) {
                if let Some(counts) = &step.lint {
                    put!(body, "<p class=\"muted\">{}</p>\n", lint_line(counts, step.lint_blocking, l));
                }
                shots(&mut body, summary, &step.shots, true, l);
                answers(&mut body, &step.answers, l);
                if let Some(error) = &step.error {
                    put!(body, "<p class=\"error\">{}</p>\n", tw(l, "replay-report-error", &[("text", error)]));
                }
            } else {
                put!(body, "<p class=\"muted\">{}</p>\n", t(l, "replay-report-step-missing"));
            }
            body.push_str("</div>\n");
        }
        body.push_str("</div>\n</section>\n");
    }
    put!(body, "<section id=\"final\">\n<h2>{}</h2>\n<div class=\"columns\">\n", t(l, "replay-report-final-decks"));
    for (summary, run) in c.runs.iter().zip(runs) {
        put!(body, "<div>\n<h3>{}</h3>\n", escape(&summary.agent.dir_name()));
        if let Some(last) = run.steps.last() {
            shots(&mut body, summary, &last.shots, false, l);
        }
        if let Some(judged) = &run.final_judged {
            judged_block(&mut body, judged, l);
        } else {
            put!(body, "<p class=\"muted\">{}</p>\n", t(l, "replay-report-not-judged"));
        }
        body.push_str("</div>\n");
    }
    body.push_str("</div>\n</section>\n");
    let title = l.tr_with("replay-report-comparison-title", &[("scenario", scenario.into())]);
    page(&title, &body, l)
}

fn headline_table(body: &mut String, c: &Comparison, l: &Localizer) {
    put!(body, "<section>\n<h2>{}</h2>\n<table>\n<tr>", t(l, "replay-report-vs-first"));
    for key in ["agent", "headline"] {
        put!(body, "<th>{}</th>", t(l, &format!("replay-report-col-{key}")));
    }
    for key in DIMENSIONS {
        put!(body, "<th>{}</th>", t(l, key));
    }
    for key in ["steps-mean", "cost", "duration", "flagged", "routes", "lint", "cache"] {
        put!(body, "<th>{}</th>", t(l, &format!("replay-report-col-{key}")));
    }
    body.push_str("</tr>\n");
    for run in &c.runs {
        put!(
            body,
            "<tr><td>{}</td><td>{} {}</td>",
            escape(&run.agent.dir_name()),
            number(run.headline),
            delta_span(run.headline_delta)
        );
        for i in 0..DIMENSIONS.len() {
            let score = run.scores.map(|s| s.values()[i]);
            let delta = run.delta.map(|d| d.values()[i]);
            put!(body, "<td>{} {}</td>", number(score), delta_span(delta));
        }
        let seconds = tw(l, "replay-report-seconds", &[("seconds", &(run.duration_ms / 1000).to_string())]);
        put!(
            body,
            "<td>{}</td><td>{}</td><td>{seconds}</td><td>{}</td><td>{}</td><td>{} {}</td><td>{}</td></tr>\n",
            number(run.steps_mean),
            cost(run, l),
            run.flagged,
            routes(run, l),
            run.lint.map_or_else(|| "-".to_owned(), |n| n.to_string()),
            lint_delta_span(run.lint_delta),
            cache_percent(run.cache)
                .map_or_else(|| "-".to_owned(), |share| l.tr_with("replay-report-percent", &[("share", share.into())]))
        );
    }
    body.push_str("</table>\n</section>\n");
}

/// One line per run whose fulfilment judge ran: its cost, its share of the agent and judge cost, and its outcomes.
fn fulfilment_lines(body: &mut String, c: &Comparison, l: &Localizer) {
    let rows: Vec<_> = c.rows().into_iter().filter_map(|r| r.fulfilment.map(|f| (r.agent, f))).collect();
    if rows.is_empty() {
        return;
    }
    body.push_str("<section class=\"fulfilment\">\n");
    for (agent, f) in rows {
        let args = f.args(&agent);
        let args: Vec<(&str, &str)> = args.iter().map(|(k, v)| (*k, v.as_str())).collect();
        put!(body, "<p>{}</p>\n", tw(l, "replay-report-fulfilment", &args));
    }
    body.push_str("</section>\n");
}

fn cost(run: &RunSummary, l: &Localizer) -> String {
    let known = format!("{:.4}", run.cost.known_usd);
    match run.cost.unknown_turns {
        0 => known,
        n => tw(l, "replay-report-cost-unknown", &[("cost", &known), ("unknown", &n.to_string())]),
    }
}

/// The router's split, `simple N/M, fallbacks K`; `-` for a run with one target.
fn routes(run: &RunSummary, l: &Localizer) -> String {
    if run.routed == 0 {
        return "-".to_owned();
    }
    let args = [("simple", run.simple.into()), ("routed", run.routed.into()), ("fallbacks", run.fallbacks.into())];
    escape(&l.tr_with("replay-report-routes", &args))
}

fn number(v: Option<f32>) -> String {
    v.map_or_else(|| "-".to_owned(), |v| format!("{v:.2}"))
}

/// A signed delta, green when positive and red when negative; `-` when unknown.
fn delta_span(delta: Option<f32>) -> String {
    match delta {
        None => "<span class=\"delta\">-</span>".to_owned(),
        Some(d) => {
            let class = if d > 0.0 {
                "delta pos"
            } else if d < 0.0 {
                "delta neg"
            } else {
                "delta"
            };
            format!("<span class=\"{class}\">{d:+.2}</span>")
        }
    }
}

/// A signed change of the lint findings, red when they grow (fewer is better); `-` when unknown.
fn lint_delta_span(delta: Option<i64>) -> String {
    match delta {
        None => "<span class=\"delta\">-</span>".to_owned(),
        Some(d) => {
            let class = match d.signum() {
                1 => "delta neg",
                -1 => "delta pos",
                _ => "delta",
            };
            format!("<span class=\"{class}\">{d:+}</span>")
        }
    }
}

/// The address of `file`, a slide file name of a run, from the run's folder `dir`.
///
/// `file` is untrusted, so it may not climb (`..`); only the folder part may.
fn shot_src(dir: &Path, file: &str) -> Option<String> {
    let file = rel_url(Path::new(file), false)?;
    if dir.as_os_str().is_empty() { Some(file) } else { Some(format!("{}/{file}", rel_url(dir, true)?)) }
}

/// A run's slides as thumbnails, addressed from its folder.
fn shots(body: &mut String, run: &RunSummary, shots: &[SlideShot], outline_changed: bool, l: &Localizer) {
    let figures: String = shots
        .iter()
        .map(|s| figure(shot_src(&run.dir, &s.file).as_deref(), &s.slide, outline_changed && s.changed, l))
        .collect();
    if !figures.is_empty() {
        put!(body, "<div class=\"shots\">{figures}</div>\n");
    }
}

#[cfg(test)]
#[path = "compare_report_tests.rs"]
mod compare_report_tests;
