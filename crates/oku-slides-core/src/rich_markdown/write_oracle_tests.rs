//! Oracle: the former edge normalization recomputed `steps` at every fix
//! (~O(n³) in runs). The linear version must give the same result.

use crate::Run;
use speculoos::prelude::*;

use super::write_tests::{ALPHABET, Rng};
use super::*;

/// Former version of `runs_to_markdown`, kept as it was.
fn old_runs_to_markdown(runs: &[Run]) -> String {
    let mut runs = runs.to_vec();
    merge(&mut runs);
    while let Some(fix) = violation(&runs) {
        // Invariant: if nothing moves, `violation` would return the same fix forever.
        if !apply(&mut runs, fix) {
            break;
        }
    }
    write_runs(&runs, &old_steps(&runs))
}
fn old_steps(runs: &[Run]) -> Vec<Step> {
    let mut stack: Vec<Mark> = Vec::new();
    let mut out = Vec::with_capacity(runs.len() + 1);
    for (i, r) in runs.iter().enumerate() {
        let mut step = Step::default();
        if let Some(depth) = stack.iter().position(|&m| barrier(r) || !m.of(r)) {
            step.close = stack.drain(depth..).rev().collect();
        }
        step.kept = stack.clone();
        if !barrier(r) {
            // The longest outside: it stays open the longest.
            let span = |m: Mark| runs[i..].iter().take_while(|r| !barrier(r) && m.of(r)).count();
            let mut open: Vec<Mark> = Mark::ALL.into_iter().filter(|&m| m.of(r) && !stack.contains(&m)).collect();
            open.sort_by_key(|&m| std::cmp::Reverse(span(m)));
            stack.extend(&open);
            step.open = open;
        }
        out.push(step);
    }
    out.push(Step { close: stack.into_iter().rev().collect(), ..Step::default() });
    out
}
/// Character to take out of its delimiters: first or last of run `run`.
struct Fix {
    run: usize,
    first: bool,
    /// Emphases still open around: the character taken out keeps them.
    kept: Vec<Mark>,
    /// The link it keeps: only a link's edge space keeps one.
    link: Option<String>,
}

/// First edge character CommonMark would not read as written.
fn violation(runs: &[Run]) -> Option<Fix> {
    // Edge spaces of a highlight or a link keep only its link (see markdownHighlight.ts).
    for (i, r) in runs.iter().enumerate() {
        if barrier(r) && (r.bold || r.italic || r.highlight.is_some()) {
            let link = r.link.clone();
            if class(r.t.chars().next()) == Class::Space {
                return Some(Fix { run: i, first: true, kept: Vec::new(), link });
            }
            if class(r.t.chars().last()) == Class::Space {
                return Some(Fix { run: i, first: false, kept: Vec::new(), link });
            }
        }
    }
    for (k, step) in old_steps(runs).into_iter().enumerate() {
        // A barrier's brackets, `==` and `{n}` count as punctuation.
        let a = match k.checked_sub(1).map(|j| &runs[j]) {
            Some(r) if barrier(r) => Class::Punct,
            Some(r) => class(r.t.chars().last()),
            None => Class::Space,
        };
        let b = match runs.get(k) {
            Some(r) if barrier(r) => Class::Punct,
            Some(r) => class(r.t.chars().next()),
            None => Class::Space,
        };
        // Closers and openers are `*`: a single run between `a` and `b`,
        // which must be able to close (on the `a` side) and open (on the `b` side).
        if !step.close.is_empty() && (a == Class::Space || (a == Class::Punct && b == Class::Alnum)) {
            return Some(Fix { run: k - 1, first: false, kept: step.kept, link: None });
        }
        if !step.open.is_empty() && (b == Class::Space || (b == Class::Punct && a == Class::Alnum)) {
            return Some(Fix { run: k, first: true, kept: step.kept, link: None });
        }
    }
    None
}

/// Takes the character out: it becomes a run with only the emphases `kept`.
/// Each move removes formatting, so normalization ends.
fn apply(runs: &mut Vec<Run>, fix: Fix) -> bool {
    let Fix { run, first, kept, link } = fix;
    let r = &mut runs[run];
    let c = if first { r.t.chars().next() } else { r.t.chars().last() };
    let Some(c) = c else { return false };
    if first {
        r.t.drain(..c.len_utf8());
    } else {
        r.t.pop();
    }
    let moved = Run { bold: kept.contains(&Mark::Bold), italic: kept.contains(&Mark::Italic), link, ..Run::plain(c) };
    runs.insert(if first { run } else { run + 1 }, moved);
    merge(runs);
    true
}

/// Neighbouring runs of the same format merged, empty runs removed.
fn merge(runs: &mut Vec<Run>) {
    let same =
        |a: &Run, b: &Run| a.bold == b.bold && a.italic == b.italic && a.link == b.link && a.highlight == b.highlight;
    let mut out: Vec<Run> = Vec::with_capacity(runs.len());
    for r in runs.drain(..).filter(|r| !r.t.is_empty()) {
        match out.last_mut() {
            Some(last) if same(last, &r) => last.t.push_str(&r.t),
            _ => out.push(r),
        }
    }
    *runs = out;
}

/// Finely cut paragraphs: short runs, edges loaded with spaces and punctuation.
fn fragmented(rng: &mut Rng, runs: usize) -> Vec<Run> {
    const EDGES: &[char] = &[' ', ' ', '\t', '\u{feff}', '!', '"', '*', '-', '.', 'Ⓐ', 'a', 'é', '1', '😀', '\u{85}'];
    (0..runs)
        .map(|_| {
            let t: String = (0..=rng.below(4))
                .map(|_| {
                    if rng.below(2) == 0 { EDGES[rng.below(EDGES.len())] } else { ALPHABET[rng.below(ALPHABET.len())] }
                })
                .collect();
            Run {
                bold: rng.below(2) == 0,
                italic: rng.below(2) == 0,
                link: (rng.below(8) == 0).then(|| ["https://a.b/x", "https://a.b/y"][rng.below(2)].to_owned()),
                highlight: (rng.below(6) == 0).then(|| 1 + u8::try_from(rng.below(3)).unwrap()),
                ..Run::plain(t)
            }
        })
        .collect()
}

/// What writing reads of a run: text, bold, italic, link, highlight.
type Shape = (String, bool, bool, Option<String>, Option<u8>);

/// What writing reads of each run.
fn shape(runs: &[Run]) -> Vec<Shape> {
    runs.iter().map(|r| (r.t.clone(), r.bold, r.italic, r.link.clone(), r.highlight)).collect()
}

#[test]
fn runs_to_markdown_generated_paragraphs_match_old_algorithm() {
    let mut rng = Rng(217);
    for case in 0..20_000 {
        let size = 1 + rng.below(if case % 10 == 0 { 60 } else { 12 });
        let runs = fragmented(&mut rng, size);
        asserting(&format!("{runs:?}")).that(&runs_to_markdown(&runs)).is_equal_to(old_runs_to_markdown(&runs));
    }
}

#[test]
fn normalize_generated_paragraphs_match_old_runs() {
    let mut rng = Rng(1217);
    for _ in 0..5_000 {
        let size = 1 + rng.below(20);
        let runs = fragmented(&mut rng, size);
        let mut old = runs.clone();
        merge(&mut old);
        while let Some(fix) = violation(&old) {
            if !apply(&mut old, fix) {
                break;
            }
        }
        asserting(&format!("{runs:?}")).that(&shape(&normalize(&runs))).is_equal_to(shape(&old));
    }
}

#[test]
fn normalize_five_thousand_runs_is_fast_and_keeps_the_text() {
    let runs = fragmented(&mut Rng(5000), 5_000);
    let start = std::time::Instant::now();
    let normalized = normalize(&runs);
    let markdown = runs_to_markdown(&runs);
    // The old algorithm took minutes here; a few milliseconds are enough.
    asserting("loose bound, even under load").that(&start.elapsed().as_secs()).is_less_than(5);
    let text = |runs: &[Run]| runs.iter().map(|r| r.t.as_str()).collect::<String>();
    asserting("no text lost").that(&text(&normalized)).is_equal_to(text(&runs));
    asserting("markdown written").that(&markdown.is_empty()).is_false();
}
