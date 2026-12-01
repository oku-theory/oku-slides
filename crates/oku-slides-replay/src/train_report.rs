//! The HTML page of a training: the headline curve, every iteration and the best variant's diff.

use similar::{ChangeTag, TextDiff};

use oku_slides_i18n::Localizer;

use crate::html::{escape, page, put, t, tw};
use crate::train::TrainLog;
use crate::variant::VariantFiles;

/// Width and height of the curve, in SVG units.
const W: f32 = 640.0;
const H: f32 = 200.0;
/// Margin around the plot.
const PAD: f32 = 24.0;

/// The training `log` as a complete page in the language of `l`, with the diff of `best` against
/// `start`.
#[must_use]
pub fn render_train_report(log: &TrainLog, start: &VariantFiles, best: &VariantFiles, l: &Localizer) -> String {
    let mut body = String::new();
    put!(body, "<h1>{}</h1>\n<p class=\"meta\">", t(l, "replay-report-train-title"));
    put!(body, "{}", tw(l, "replay-report-cost", &[("cost", &format!("{:.4}", log.cost.known_usd))]));
    if log.cost.unknown_turns > 0 {
        let unknown = log.cost.unknown_turns.to_string();
        put!(body, " ({})", tw(l, "replay-report-unknown-turns", &[("unknown", &unknown)]));
    }
    put!(body, " · {}</p>\n", tw(l, "replay-report-train-best", &[("path", &log.best.display().to_string())]));
    curve(&mut body, log, l);
    table(&mut body, log, l);
    diff(&mut body, start, best, l);
    page(&l.tr("replay-report-train-title"), &body, l)
}

/// The mean train headline over agents, when every agent has one.
fn mean(values: &[Option<f32>]) -> Option<f32> {
    let values: Option<Vec<f32>> = values.iter().copied().collect();
    let values = values.filter(|v| !v.is_empty())?;
    #[expect(clippy::cast_precision_loss, reason = "a handful of agents")]
    let n = values.len() as f32;
    Some(values.iter().sum::<f32>() / n)
}

/// The mean train headline of each iteration, as an SVG line on the 1..=5 scale; kept points filled.
fn curve(body: &mut String, log: &TrainLog, l: &Localizer) {
    put!(body, "<section>\n<h2>{}</h2>\n", t(l, "replay-report-train-curve"));
    let last = log.iterations.last().map_or(1, |it| it.n.max(1));
    #[expect(clippy::cast_precision_loss, reason = "a few iterations")]
    let x = |n: u32| PAD + (W - 2.0 * PAD) * n as f32 / last as f32;
    let y = |h: f32| H - PAD - (H - 2.0 * PAD) * (h.clamp(1.0, 5.0) - 1.0) / 4.0;
    put!(
        body,
        "<svg viewBox=\"0 0 {W} {H}\" width=\"100%\" role=\"img\" aria-label=\"{}\">\n",
        t(l, "replay-report-train-curve")
    );
    for h in 1..=5 {
        #[expect(clippy::cast_precision_loss, reason = "1 to 5")]
        let yy = y(h as f32);
        put!(
            body,
            "<line x1=\"{PAD}\" x2=\"{}\" y1=\"{yy:.1}\" y2=\"{yy:.1}\" stroke=\"currentColor\" stroke-opacity=\"0.15\"/>",
            W - PAD
        );
        put!(body, "<text x=\"4\" y=\"{:.1}\" font-size=\"10\" fill=\"currentColor\">{h}</text>\n", yy + 3.0);
    }
    let points: Vec<(u32, f32, bool)> =
        log.iterations.iter().filter_map(|it| mean(&it.train).map(|h| (it.n, h, it.kept))).collect();
    let line: Vec<String> = points.iter().map(|(n, h, _)| format!("{:.1},{:.1}", x(*n), y(*h))).collect();
    if line.len() > 1 {
        put!(
            body,
            "<polyline points=\"{}\" fill=\"none\" stroke=\"currentColor\" stroke-opacity=\"0.5\"/>\n",
            line.join(" ")
        );
    }
    for (n, h, kept) in &points {
        let (class, fill) = if *kept { ("kept", "currentColor") } else { ("rejected", "none") };
        put!(
            body,
            "<circle class=\"{class}\" cx=\"{:.1}\" cy=\"{:.1}\" r=\"4\" fill=\"{fill}\" stroke=\"currentColor\"><title>{n}: {h:.2}</title></circle>\n",
            x(*n),
            y(*h)
        );
    }
    body.push_str("</svg>\n</section>\n");
}

/// One row per iteration: scores per agent, kept, reason and rationale.
fn table(body: &mut String, log: &TrainLog, l: &Localizer) {
    put!(body, "<section>\n<h2>{}</h2>\n<table>\n<tr><th>#</th>", t(l, "replay-report-train-iterations"));
    for agent in &log.agents {
        let name = agent.dir_name();
        put!(body, "<th>{}</th>", tw(l, "replay-report-train-col-train", &[("agent", &name)]));
        put!(body, "<th>{}</th>", tw(l, "replay-report-train-col-holdout", &[("agent", &name)]));
    }
    for key in ["kept", "reason", "rationale"] {
        put!(body, "<th>{}</th>", t(l, &format!("replay-report-train-col-{key}")));
    }
    body.push_str("</tr>\n");
    let number = |v: Option<&Option<f32>>| v.copied().flatten().map_or_else(|| "-".to_owned(), |v| format!("{v:.2}"));
    for it in &log.iterations {
        put!(body, "<tr><td>{}</td>", it.n);
        for i in 0..log.agents.len() {
            put!(body, "<td>{}</td><td>{}</td>", number(it.train.get(i)), number(it.holdout.get(i)));
        }
        let kept = if it.kept { "<span class=\"delta pos\">✓</span>" } else { "" };
        put!(body, "<td>{kept}</td><td>{}</td><td>{}</td></tr>\n", escape(&it.reason), escape(&it.rationale));
    }
    body.push_str("</table>\n</section>\n");
}

/// A line diff of every file that differs between `start` and `best`.
fn diff(body: &mut String, start: &VariantFiles, best: &VariantFiles, l: &Localizer) {
    put!(body, "<section>\n<h2>{}</h2>\n", t(l, "replay-report-train-diff"));
    let mut paths: Vec<&str> = start.paths().chain(best.paths()).collect();
    paths.sort_unstable();
    paths.dedup();
    let mut changed = false;
    for path in paths {
        let (old, new) = (start.bytes(path).unwrap_or_default(), best.bytes(path).unwrap_or_default());
        if old == new {
            continue;
        }
        changed = true;
        put!(body, "<h3>{}</h3>\n", escape(path));
        let (Ok(old), Ok(new)) = (std::str::from_utf8(old), std::str::from_utf8(new)) else {
            put!(body, "<p class=\"muted\">{}</p>\n", t(l, "replay-report-train-binary"));
            continue;
        };
        body.push_str("<pre class=\"diff\">");
        for change in TextDiff::from_lines(old, new).iter_all_changes() {
            let line = escape(change.value().trim_end_matches('\n'));
            match change.tag() {
                ChangeTag::Delete => put!(body, "<del>- {line}</del>\n"),
                ChangeTag::Insert => put!(body, "<ins>+ {line}</ins>\n"),
                ChangeTag::Equal => put!(body, "  {line}\n"),
            }
        }
        body.push_str("</pre>\n");
    }
    if !changed {
        put!(body, "<p class=\"muted\">{}</p>\n", t(l, "replay-report-train-unchanged"));
    }
    body.push_str("</section>\n");
}

#[cfg(test)]
#[path = "train_report_tests.rs"]
mod train_report_tests;
