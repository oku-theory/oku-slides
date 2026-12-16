//! The HTML files of `replay`: a run's `report.html` and the `compare.html` of several runs.

use std::path::{Path, PathBuf};

use color_eyre::eyre::Result;
use oku_slides_i18n::{FluentValue, Localizer};
use oku_slides_platform::Platform;
use oku_slides_platform::storage;
use oku_slides_replay::{
    CompareRow, Comparison, References, ReplayError, RunRecord, Scenario, compare, render_comparison, render_report,
    write_bytes, write_json,
};

use crate::out::Out;
use crate::replay::absolute;
use crate::replay::args::CompareArgs;
use crate::replay::driver::replay;
use crate::replay::outdir::check_out_dir;

/// The report of a run, in its agent folder.
const REPORT_FILE: &str = "report.html";
/// The comparison, beside the folders of the runs.
const COMPARE_FILE: &str = "compare.html";
/// The scores of the agents of one `replay run`, beside their folders.
const MATRIX_FILE: &str = "matrix.json";

/// Writes `run_dir/report.html` for `record`; `refs` are the reference files copied into the run.
///
/// # Errors
/// `Write` when the file cannot be written.
pub(crate) fn write_report(
    platform: &Platform,
    scenario: &Scenario,
    record: &RunRecord,
    run_dir: &Path,
    refs: &References,
    l: &Localizer,
) -> Result<()> {
    let html = render_report(record, scenario, refs, l);
    let path = run_dir.join(REPORT_FILE);
    write_bytes(&platform.storage, &path, html.into_bytes()).map_err(|e| replay(&e, l))
}

/// `replay compare`: reads the runs, writes the comparison page and prints one row per run.
///
/// # Errors
/// A run folder that cannot be read, fewer than two runs, runs that are not comparable, an output
/// folder git would track, or a file that cannot be written.
pub(crate) fn compare_runs(args: &CompareArgs, platform: &Platform, out: &mut Out<'_>) -> Result<()> {
    let l = out.localizer();
    let to_err = |e: ReplayError| replay(&e, l);
    let Some(first) = args.run_dirs.first() else { return Err(to_err(ReplayError::compare_too_few())) };
    let target = if let Some(out) = &args.out {
        absolute(out).map_err(to_err)?
    } else {
        let first = absolute(first).map_err(to_err)?;
        let Some(parent) = first.parent() else { return Err(to_err(ReplayError::read(&first, "no parent folder"))) };
        parent.join(COMPARE_FILE)
    };
    let folder = target.parent().ok_or_else(|| to_err(ReplayError::write(&target, "no parent folder")))?;
    check_out_dir(folder).map_err(|e| crate::replay::driver::cli(e, l))?;
    let base = storage::canonical(folder).map_err(|e| to_err(ReplayError::read(folder, e)))?;
    let mut runs = Vec::new();
    for dir in &args.run_dirs {
        let dir = storage::canonical(&absolute(dir).map_err(to_err)?).map_err(|e| to_err(ReplayError::read(dir, e)))?;
        let record = RunRecord::load(&platform.storage, &dir).map_err(to_err)?;
        runs.push((relative(&base, &dir), record));
    }
    let comparison = compare(&runs).map_err(to_err)?;
    let records: Vec<RunRecord> = runs.into_iter().map(|(_, record)| record).collect();
    let html = render_comparison(&comparison, &records, l);
    write_bytes(&platform.storage, &target, html.into_bytes()).map_err(to_err)?;
    print_comparison(out, &comparison, &target)
}

/// Writes `matrix.json` and `report.html` beside the agent folders of the runs of one `replay run`.
///
/// # Errors
/// Runs that are not comparable, or a file that cannot be written.
pub(crate) fn write_matrix(
    platform: &Platform,
    folder: &Path,
    records: Vec<RunRecord>,
    l: &Localizer,
    out: &mut Out<'_>,
) -> Result<()> {
    let to_err = |e: ReplayError| replay(&e, l);
    let named: Vec<(PathBuf, RunRecord)> =
        records.into_iter().map(|record| (PathBuf::from(record.meta.agent.dir_name()), record)).collect();
    let comparison = compare(&named).map_err(to_err)?;
    let records: Vec<RunRecord> = named.into_iter().map(|(_, record)| record).collect();
    write_json(&platform.storage, &folder.join(MATRIX_FILE), &comparison).map_err(to_err)?;
    let target = folder.join(REPORT_FILE);
    write_bytes(&platform.storage, &target, render_comparison(&comparison, &records, l).into_bytes())
        .map_err(to_err)?;
    print_comparison(out, &comparison, &target)
}

/// One line per run, then where the page is.
fn print_comparison(out: &mut Out<'_>, comparison: &Comparison, target: &Path) -> Result<()> {
    for row in comparison.rows() {
        if row.routed > 0 {
            out.line("cli-replay-compare-routes", &route_args(&row))?;
        }
        let (cache_key, cache) = cache_line(&row);
        let fulfilment = row.fulfilment.as_ref().map(|f| f.args(&row.agent).map(|(k, v)| (k, v.into())));
        out.line(
            "cli-replay-compare-row",
            &[
                ("agent", row.agent.into()),
                ("headline", row.headline.into()),
                ("delta", row.delta.into()),
                ("steps", row.steps.into()),
                ("cost", row.cost.into()),
                ("unknown", row.unknown_turns.into()),
                ("flagged", row.flagged.into()),
            ],
        )?;
        out.line(cache_key, &cache)?;
        if let Some(args) = fulfilment {
            out.line("replay-report-fulfilment", &args)?;
        }
    }
    out.line("cli-replay-compared", &[("path", target.display().to_string().into())])?;
    Ok(())
}

/// The arguments of `cli-replay-compare-routes` for `row`: simple N/M, fallbacks K.
fn route_args(row: &CompareRow) -> [(&'static str, FluentValue<'static>); 4] {
    [
        ("agent", row.agent.clone().into()),
        ("simple", row.simple.into()),
        ("routed", row.routed.into()),
        ("fallbacks", row.fallbacks.into()),
    ]
}

/// The cache line of `row`: its share, or a line saying it is unknown, never left out.
fn cache_line(row: &CompareRow) -> (&'static str, Vec<(&'static str, FluentValue<'static>)>) {
    let agent = ("agent", row.agent.clone().into());
    match &row.cache {
        Some(share) => ("cli-replay-compare-cache", vec![agent, ("share", share.clone().into())]),
        None => ("cli-replay-compare-cache-unknown", vec![agent]),
    }
}

/// `target` as a path from `base`: both absolute and canonical, so `..` steps only go up.
fn relative(base: &Path, target: &Path) -> PathBuf {
    let base: Vec<_> = base.components().collect();
    let target: Vec<_> = target.components().collect();
    let common = base.iter().zip(&target).take_while(|(a, b)| a == b).count();
    let ups = std::iter::repeat_n(std::ffi::OsStr::new(".."), base.len() - common);
    ups.chain(target[common..].iter().map(|c| c.as_os_str())).collect()
}

#[cfg(test)]
#[path = "report_cmd_tests.rs"]
mod report_cmd_tests;
