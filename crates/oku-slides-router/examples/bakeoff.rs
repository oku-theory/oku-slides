//! Router model bake-off: scores a model on labelled turns.
//!
//! `cargo run -p oku-slides-router --example bakeoff --release -- \
//!   <labels.jsonl> <model.gguf> <tokenizer.json> [router.md]`
//!
//! Without `router.md`, it reads the app's: `oku-slides-agent/src/instructions/router.md`.
//!
//! Each JSONL line is `{"step", "message", "slides", "attachments", "label"}` (`label` is
//! `simple` or `complex`). Prints accuracy, recall on `complex` (the costly error is a complex turn
//! routed to simple), p50/p95 latency after warm-up, load time and RSS.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use color_eyre::eyre::{Result, WrapErr, eyre};
use oku_slides_router::{Loaded, Role, RouteReason, TurnFacts, chat_prompt, decide, prompt};
use serde::Deserialize;
use sysinfo::{Pid, ProcessesToUpdate, System};

/// Prompts run untimed before the measure, to warm the kernels up.
const WARMUP: usize = 3;
/// Route chosen above this `p_simple`: the cut-off fitted on the 38 labels with the tuned router.md
/// (the best accuracy that keeps complex recall at 0.9 or more), so the figures printed here are
/// in-sample; the held-out ones come from leave-one-out, in the bake-off notes.
const THRESHOLD: f32 = 0.168;

#[derive(Debug, Deserialize)]
struct Turn {
    step: u32,
    message: String,
    slides: Option<u32>,
    attachments: u32,
    label: String,
}

fn rss_mb(system: &mut System) -> f64 {
    let pid = Pid::from_u32(std::process::id());
    system.refresh_processes(ProcessesToUpdate::Some(&[pid]), true);
    #[expect(clippy::cast_precision_loss, reason = "a size in MB for display")]
    system.process(pid).map_or(0.0, |p| p.memory() as f64 / 1_048_576.0)
}

fn percentile(sorted: &[Duration], p: f64) -> Duration {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_precision_loss,
        reason = "an index into a short list"
    )]
    let i = ((sorted.len() as f64 - 1.0) * p).round() as usize;
    sorted.get(i).copied().unwrap_or_default()
}

fn main() -> Result<()> {
    color_eyre::install()?;
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [labels, gguf, tokenizer, rest @ ..] = args.as_slice() else {
        return Err(eyre!("usage: bakeoff <labels.jsonl> <model.gguf> <tokenizer.json> [router.md]"));
    };
    let instruction = match rest.first() {
        Some(path) => std::fs::read_to_string(path).wrap_err("reading router.md")?,
        None => include_str!("../../oku-slides-agent/src/instructions/router.md").to_owned(),
    };
    let turns = std::fs::read_to_string(labels)
        .wrap_err("reading labels")?
        .lines()
        .map(serde_json::from_str::<Turn>)
        .collect::<Result<Vec<_>, _>>()
        .wrap_err("parsing labels")?;

    let device = if cfg!(target_os = "macos") { candle_core_device()? } else { candle_core::Device::Cpu };
    let mut system = System::new();
    let rss_before = rss_mb(&mut system);
    let started = Instant::now();
    let mut model = Loaded::load(&PathBuf::from(gguf), &PathBuf::from(tokenizer), &device)?;
    let load = started.elapsed();
    let simple = model.first_token(" simple")?;
    let complex = model.first_token(" complex")?;

    let prompt_of = |t: &Turn| {
        let facts = TurnFacts {
            text: t.message.clone(),
            attachments: t.attachments as usize,
            slides: t.slides.map(|n| n as usize),
            first: false,
            tune: false,
            deck: true,
        };
        chat_prompt(&prompt(&instruction, &facts), "Route:")
    };
    for t in turns.iter().cycle().take(WARMUP) {
        model.next_token_logits(&prompt_of(t))?;
    }

    let (mut correct, mut complex_total, mut complex_hit) = (0_usize, 0_usize, 0_usize);
    let mut times = Vec::new();
    let mut scored = Vec::new();
    for t in &turns {
        let prompt = prompt_of(t);
        let start = Instant::now();
        let logits = model.next_token_logits(&prompt)?;
        times.push(start.elapsed());
        let at = |id: u32| logits.get(id as usize).copied().ok_or_else(|| eyre!("token {id} outside the logits"));
        let (ls, lc) = (at(simple)?, at(complex)?);
        let route = decide(ls, lc, THRESHOLD);
        let RouteReason::Decided { p_simple } = route.reason else { return Err(eyre!("decide gave no p_simple")) };
        let routed = if route.role == Role::Simple { "simple" } else { "complex" };
        correct += usize::from(routed == t.label);
        if t.label == "complex" {
            complex_total += 1;
            complex_hit += usize::from(routed == "complex");
        }
        scored.push((p_simple, t.label == "complex"));
        eprintln!("step {:>3} label {:<7} p_simple {p_simple:.2e} -> {routed}", t.step, t.label);
    }
    let rss = rss_mb(&mut system);
    times.sort();
    #[expect(clippy::cast_precision_loss, reason = "counts to a ratio")]
    let ratio = |a: usize, b: usize| if b == 0 { f64::NAN } else { a as f64 / b as f64 };
    println!("{} turns ({complex_total} complex)", turns.len());
    println!("accuracy {:.3}", ratio(correct, turns.len()));
    println!("complex recall {:.3}", ratio(complex_hit, complex_total));
    println!(
        "latency p50 {:.1} ms, p95 {:.1} ms",
        percentile(&times, 0.5).as_secs_f64() * 1e3,
        percentile(&times, 0.95).as_secs_f64() * 1e3
    );
    post_hoc(&scored);
    println!("load {:.2} s, rss {rss:.0} MB (before load {rss_before:.0} MB)", load.as_secs_f64());
    Ok(())
}

/// The threshold that keeps complex recall at 0.9 or more and gives the best accuracy, found on
/// the very scores it is then measured on: post hoc, an upper bound, not a result.
fn post_hoc(scored: &[(f32, bool)]) {
    let complex_total = scored.iter().filter(|(_, c)| *c).count();
    let mut best: Option<(f32, usize, usize)> = None;
    for &(candidate, _) in scored {
        // Routed to simple when p_simple is above the threshold, here just under `candidate`.
        let threshold = candidate * 0.999;
        let simple_hits = scored.iter().filter(|(p, c)| !*c && *p > threshold).count();
        let complex_hits = scored.iter().filter(|(p, c)| *c && *p <= threshold).count();
        #[expect(clippy::cast_precision_loss, reason = "counts to a ratio")]
        let recall_ok = complex_total > 0 && complex_hits as f64 / complex_total as f64 >= 0.9;
        let correct = simple_hits + complex_hits;
        if recall_ok && best.is_none_or(|(_, c, _)| correct > c) {
            best = Some((threshold, correct, complex_hits));
        }
    }
    match best {
        Some((t, correct, hits)) => {
            #[expect(clippy::cast_precision_loss, reason = "counts to a ratio")]
            let (acc, rec) = (correct as f64 / scored.len() as f64, hits as f64 / complex_total as f64);
            println!("post hoc, complex recall >= 0.9: threshold {t:.2e}, accuracy {acc:.3}, complex recall {rec:.3}");
        }
        None => println!("post hoc: no threshold keeps complex recall >= 0.9"),
    }
}

/// The Metal device (macOS).
#[cfg(target_os = "macos")]
fn candle_core_device() -> Result<candle_core::Device> {
    Ok(candle_core::Device::new_metal(0)?)
}

#[cfg(not(target_os = "macos"))]
fn candle_core_device() -> Result<candle_core::Device> {
    Ok(candle_core::Device::Cpu)
}
