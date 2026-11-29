//! Paragraphs → editing markdown, read back by `read.rs` and by `@lezer/markdown` (TS).
//!
//! Emphases shared by neighbouring runs stay open (a stack, the longest
//! outside); highlights and links carry their own delimiters. Before writing,
//! the edges CommonMark would not read as written leave their delimiters:
//! only formatting on spaces and punctuation can be lost there, never text.
//! Contract: `fixtures/markdown.json` and `fixtures/markdown-corpus.json`.

use unicode_properties::{GeneralCategoryGroup, UnicodeGeneralCategory};

use crate::{ListKind, Paragraph, Run, encode_link_url};

/// Editing markdown: one paragraph per line, `#` to `######` for a heading,
/// `- ` for a bullet, `1. ` for a numbered list, the rest as inline markdown.
#[must_use]
pub fn paragraphs_to_markdown(paras: &[Paragraph]) -> String {
    let mut out = String::new();
    let mut n = 0;
    for (i, p) in paras.iter().enumerate() {
        if i > 0 {
            out.push('\n');
        }
        // A heading wins over a list (concurrent merge of the two marks).
        let list = if p.heading.is_some() { None } else { p.list };
        if let Some(h) = p.heading {
            out.push_str(&"#".repeat(usize::from(h.get())));
            out.push(' ');
        }
        match list {
            Some(ListKind::Bullet) => out.push_str("- "),
            Some(ListKind::Number) => {
                n += 1;
                out.push_str(&n.to_string());
                out.push_str(". ");
            }
            None => {}
        }
        // As in the render: any other paragraph ends the numbered list.
        if list != Some(ListKind::Number) {
            n = 0;
        }
        out.push_str(&escape_block_marker(&runs_to_markdown(&p.runs)));
    }
    out
}

/// Text that starts like a prefix (`# `, `- `, `1. `) must not become one.
fn escape_block_marker(line: &str) -> String {
    let hashes = line.bytes().take_while(|b| *b == b'#').count();
    if (1..=6).contains(&hashes) && line[hashes..].starts_with(' ') {
        return format!("\\{line}");
    }
    if line.starts_with("- ") {
        return format!("\\{line}");
    }
    let digits = line.chars().take_while(char::is_ascii_digit).count();
    if digits > 0 && line[digits..].starts_with(". ") {
        return format!("{}\\{}", &line[..digits], &line[digits..]);
    }
    line.to_owned()
}

/// Runs as inline markdown; `color` and `size` have no markdown form.
fn runs_to_markdown(runs: &[Run]) -> String {
    let runs = normalize(runs);
    write_runs(&runs, &steps(&runs))
}

/// Normalized runs as inline markdown, with the emphasis `steps` between them.
fn write_runs(runs: &[Run], steps: &[Step]) -> String {
    let mut out = String::new();
    let mut after_highlight = false;
    for (i, r) in runs.iter().enumerate() {
        let step = &steps[i];
        for m in step.close.iter().chain(&step.open) {
            out.push_str(m.delimiter());
        }
        if !step.open.is_empty() {
            after_highlight = false;
        }
        if joined(runs, i).is_some() {
            continue;
        }
        if barrier(r) {
            // Spaces sharing the link go inside its brackets, as they read back.
            let lead = i.checked_sub(1).filter(|&p| joined(runs, p) == Some(Join::Next)).map(|p| runs[p].t.as_str());
            let trail = (joined(runs, i + 1) == Some(Join::Previous)).then(|| runs[i + 1].t.as_str());
            let t = format!("{}{}{}", lead.unwrap_or_default(), r.t, trail.unwrap_or_default());
            let next = runs.get(i + 1 + usize::from(trail.is_some()));
            out.push_str(&write_barrier(&Run { t, ..r.clone() }, next));
            after_highlight = r.link.is_none();
        } else {
            let text = escape_inline(&r.t);
            // `{n}` right after a highlight would read as its color.
            if after_highlight && text.starts_with('{') {
                out.push('\\');
            }
            out.push_str(&text);
            after_highlight = false;
        }
    }
    for m in &steps[runs.len()].close {
        out.push_str(m.delimiter());
    }
    out
}

/// Side a run of spaces with only a link is written on.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Join {
    Previous,
    Next,
}

/// Whether run `i` holds only spaces with a link, written in the brackets of
/// a formatted neighbour with the same link (the previous one first).
fn joined(runs: &[Run], i: usize) -> Option<Join> {
    let r = runs.get(i)?;
    let bare = r.link.is_some() && !r.bold && !r.italic && r.highlight.is_none() && r.t.chars().all(is_space);
    let host = |n: &Run| n.link == r.link && (n.bold || n.italic || n.highlight.is_some());
    if !bare {
        None
    } else if i.checked_sub(1).is_some_and(|p| host(&runs[p])) {
        Some(Join::Previous)
    } else {
        runs.get(i + 1).filter(|n| host(n)).map(|_| Join::Next)
    }
}

/// Emphasis written with `*`: bold or italic.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Mark {
    Bold,
    Italic,
}

impl Mark {
    const ALL: [Mark; 2] = [Mark::Bold, Mark::Italic];

    fn delimiter(self) -> &'static str {
        match self {
            Mark::Bold => "**",
            Mark::Italic => "*",
        }
    }

    fn of(self, r: &Run) -> bool {
        match self {
            Mark::Bold => r.bold,
            Mark::Italic => r.italic,
        }
    }

    fn bit(self) -> u8 {
        match self {
            Mark::Bold => 1,
            Mark::Italic => 2,
        }
    }
}

/// A highlight or a link has its own delimiters: emphasis does not cross it.
fn barrier(r: &Run) -> bool {
    r.link.is_some() || r.highlight.is_some()
}

/// Emphases closed then opened before a run.
#[derive(Default, Debug)]
struct Step {
    close: Vec<Mark>,
    /// Emphases still open between the closings and the openings.
    kept: Vec<Mark>,
    open: Vec<Mark>,
}

/// Stack transitions: `steps[i]` comes before run `i`, `steps[n]` ends the line.
fn steps(runs: &[Run]) -> Vec<Step> {
    // `spans[i][m]`: consecutive runs carrying `m` from `i`, computed once.
    let mut spans = vec![[0usize; 2]; runs.len() + 1];
    for i in (0..runs.len()).rev() {
        for m in Mark::ALL {
            if !barrier(&runs[i]) && m.of(&runs[i]) {
                spans[i][m as usize] = spans[i + 1][m as usize] + 1;
            }
        }
    }
    let mut stack: Vec<Mark> = Vec::new();
    let mut out = Vec::with_capacity(runs.len() + 1);
    for (i, r) in runs.iter().enumerate() {
        let mut step = Step::default();
        if let Some(depth) = stack.iter().position(|&m| barrier(r) || !m.of(r)) {
            step.close = stack.drain(depth..).rev().collect();
        }
        step.kept.clone_from(&stack);
        if !barrier(r) {
            // The longest outside: it stays open the longest.
            let span = |m: Mark| spans[i][m as usize];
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

/// Kind of a character for CommonMark's delimiter rules.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Class {
    /// A space, or the line edge.
    Space,
    Punct,
    Alnum,
}

/// A space as JS `\s` (Lezer) sees it: Unicode white space but U+0085, plus U+FEFF (BOM).
pub(super) fn is_space(c: char) -> bool {
    (c.is_whitespace() && c != '\u{85}') || c == '\u{feff}'
}

/// Class of a character as Lezer sees it next to a delimiter.
///
/// Lezer tests `[\p{S}\p{P}]` on a single UTF-16 unit: outside the basic plane
/// it sees half a surrogate pair, neither space nor punctuation. Ⓐ (a symbol)
/// is thus punctuation, and 😀 a letter.
pub(super) fn class(c: Option<char>) -> Class {
    match c {
        None => Class::Space,
        Some(c) if is_space(c) => Class::Space,
        Some(c)
            if u32::from(c) <= 0xFFFF
                && matches!(
                    c.general_category_group(),
                    GeneralCategoryGroup::Punctuation | GeneralCategoryGroup::Symbol
                ) =>
        {
            Class::Punct
        }
        Some(_) => Class::Alnum,
    }
}

/// Format of a character: neighbouring characters of the same format form a run.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Format<'a> {
    /// Emphases as bits (`Mark::bit`).
    marks: u8,
    link: Option<&'a str>,
    highlight: Option<u8>,
}

impl<'a> Format<'a> {
    fn of(r: &'a Run) -> Self {
        let marks = Mark::ALL.into_iter().filter(|m| m.of(r)).fold(0u8, |acc, m| acc | m.bit());
        Self { marks, link: r.link.as_deref(), highlight: r.highlight }
    }

    /// Format of a character taken out of its delimiters: only the emphases `marks`.
    fn emphasis(marks: u8) -> Self {
        Self { marks, link: None, highlight: None }
    }

    fn barrier(self) -> bool {
        self.link.is_some() || self.highlight.is_some()
    }
}

/// Emphases open before an edge, as bits.
#[derive(Clone, Copy, Default)]
struct Stack {
    open: u8,
    /// Both opened one after the other: bit of the first (outside), else 0.
    outer: u8,
}

/// Crossing an edge: emphases closed, kept, opened, then the stack after it.
///
/// Two emphases opened together are ordered by length (`steps`): the one that
/// stops first is inside and closes alone. That choice depends only on the runs
/// already read, which lets normalization run in a single pass.
struct Edge {
    close: u8,
    kept: u8,
    open: u8,
    after: Stack,
}

fn edge(stack: Stack, next: Option<Format<'_>>) -> Edge {
    let Some(marks) = next.filter(|f| !f.barrier()).map(|f| f.marks) else {
        return Edge { close: stack.open, kept: 0, open: 0, after: Stack::default() };
    };
    let kept = if stack.open & !marks == 0 {
        stack.open
    } else if stack.outer == 0 {
        // A single one open, or two opened together: each keeps its place.
        stack.open & marks
    } else if stack.outer & marks == 0 {
        0
    } else {
        stack.outer
    };
    let open = marks & !kept;
    let outer = match (kept, open) {
        (3, _) => stack.outer,
        (0, _) | (_, 0) => 0,
        _ => kept,
    };
    Edge { close: stack.open & !kept, kept, open, after: Stack { open: marks, outer } }
}

/// Class seen next to a delimiter; a barrier's brackets, `==` and `{n}` are punctuation.
fn side(c: Option<(char, Format<'_>)>) -> Class {
    match c {
        Some((_, f)) if f.barrier() => Class::Punct,
        c => class(c.map(|(c, _)| c)),
    }
}

/// Runs whose edges read as written: only spaces and punctuation lose their
/// formatting there, never text.
fn normalize(runs: &[Run]) -> Vec<Run> {
    let mut chars: Vec<(char, Format<'_>)> = runs
        .iter()
        .flat_map(|r| {
            let f = Format::of(r);
            r.t.chars().map(move |c| (c, f))
        })
        .collect();
    unformat_barrier_edge_spaces(&mut chars);
    fix_emphasis_edges(&mut chars);
    let mut out: Vec<Run> = Vec::new();
    let mut last: Option<Format<'_>> = None;
    for (c, f) in chars {
        match out.last_mut() {
            Some(r) if last == Some(f) => r.t.push(c),
            _ => {
                out.push(Run {
                    bold: f.marks & Mark::Bold.bit() != 0,
                    italic: f.marks & Mark::Italic.bit() != 0,
                    link: f.link.map(str::to_owned),
                    highlight: f.highlight,
                    ..Run::plain(c)
                });
                last = Some(f);
            }
        }
    }
    out
}

/// End of the run starting at `start`.
fn run_end(chars: &[(char, Format<'_>)], start: usize) -> usize {
    let mut end = start;
    while chars.get(end + 1).is_some_and(|&(_, f)| Some(f) == chars.get(start).map(|&(_, f)| f)) {
        end += 1;
    }
    end + 1
}

/// Edge spaces of a highlight or a link are written outside its emphases and
/// `==` (see markdownHighlight.ts), so they read back with only its link.
fn unformat_barrier_edge_spaces(chars: &mut [(char, Format<'_>)]) {
    let mut start = 0;
    while start < chars.len() {
        let end = run_end(chars, start);
        let f = chars[start].1;
        if f.barrier() {
            let lead = chars[start..end].iter().take_while(|&&(c, _)| is_space(c)).count();
            let trail = chars[start + lead..end].iter().rev().take_while(|&&(c, _)| is_space(c)).count();
            let bare = Format { link: f.link, ..Format::emphasis(0) };
            for k in (start..start + lead).chain(end - trail..end) {
                chars[k].1 = bare;
            }
        }
        start = end;
    }
}

/// Takes out of their delimiters, one by one, the edge characters CommonMark
/// would not read as written: each keeps only the emphases still open around
/// it, and reading resumes at the previous edge.
///
/// A fix at `q` changes no edge before `q`: the stack at an edge depends only
/// on the runs already read (`edge`). Each fix removes one emphasis from one
/// character, and fixes move forward: the whole stays linear.
fn fix_emphasis_edges(chars: &mut [(char, Format<'_>)]) {
    // Edges with no fix, each with the stack before it.
    let mut clean: Vec<(usize, Stack)> = Vec::new();
    let (mut p, mut stack) = (0usize, Stack::default());
    loop {
        let (prev, next) = (p.checked_sub(1).map(|i| chars[i]), chars.get(p).copied());
        let this_edge = edge(stack, next.map(|(_, f)| f));
        let (left, right) = (side(prev), side(next));
        // Closers and openers are `*`: a single run between `left` and `right`,
        // which must be able to close (on the `left` side) and open (on the `right` side).
        let fix = if this_edge.close != 0 && (left == Class::Space || (left == Class::Punct && right == Class::Alnum)) {
            p.checked_sub(1)
        } else if this_edge.open != 0 && (right == Class::Space || (right == Class::Punct && left == Class::Alnum)) {
            Some(p)
        } else {
            None
        };
        let Some(q) = fix else {
            if p == chars.len() {
                return;
            }
            clean.push((p, stack));
            stack = this_edge.after;
            p = run_end(chars, p);
            continue;
        };
        chars[q].1 = Format::emphasis(this_edge.kept);
        while clean.last().is_some_and(|&(x, _)| x >= q) {
            clean.pop();
        }
        (p, stack) = match clean.last() {
            // The run starting at `x` keeps its format up to `q`, excluded.
            Some(&(x, before)) => {
                let after = edge(before, Some(chars[x].1)).after;
                (if chars[q].1 == chars[x].1 { run_end(chars, q) } else { q }, after)
            }
            None => (0, Stack::default()),
        };
    }
}

/// A highlight or a link, with its own emphases inside.
fn write_barrier(r: &Run, next: Option<&Run>) -> String {
    // In a link, edge spaces stay inside the brackets, outside the delimiters.
    let core = r.t.trim_matches(is_space);
    let start = r.t.len() - r.t.trim_start_matches(is_space).len();
    let (lead, trail) = (&r.t[..start], &r.t[start + core.len()..]);
    let marks = match (r.bold, r.italic) {
        (true, true) => "***",
        (true, false) => "**",
        (false, true) => "*",
        (false, false) => "",
    };
    let mut body = if core.is_empty() { String::new() } else { format!("{marks}{}{marks}", escape_inline(core)) };
    if let Some(n) = r.highlight.filter(|_| !core.is_empty()) {
        // A highlight touching the next one keeps its color, even `{1}`:
        // otherwise `==a====b==` would read as a single highlight.
        let before_highlight = r.link.is_none() && next.is_some_and(|r| r.highlight.is_some());
        let color = if n == 1 && !before_highlight { String::new() } else { format!("{{{n}}}") };
        body = format!("=={body}=={color}");
    }
    let body = format!("{}{body}{}", escape_inline(lead), escape_inline(trail));
    match &r.link {
        // A leading `<` and every `\` are encoded (t-630).
        Some(url) => format!("[{body}]({})", encode_link_url(url)),
        None => body,
    }
}

/// Escapes what would read as markdown; `_` inside a word and a lone `=`
/// stay as they are.
fn escape_inline(t: &str) -> String {
    let chars: Vec<char> = t.chars().collect();
    let mut out = String::with_capacity(t.len());
    for (i, &c) in chars.iter().enumerate() {
        let intraword = || {
            let alnum =
                |j: Option<usize>| j.and_then(|j| chars.get(j)).is_some_and(|&c| class(Some(c)) == Class::Alnum);
            alnum(i.checked_sub(1)) && alnum(Some(i + 1))
        };
        // `=` next to another `=` or at the run edge could form `==`.
        let equals = || {
            [i.checked_sub(1), Some(i + 1)].into_iter().any(|j| j.and_then(|j| chars.get(j)).is_none_or(|&n| n == '='))
        };
        if matches!(c, '\\' | '*' | '[' | ']') || (c == '_' && !intraword()) || (c == '=' && equals()) {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

#[cfg(test)]
#[path = "write_tests.rs"]
mod write_tests;

#[cfg(test)]
#[path = "write_oracle_tests.rs"]
mod write_oracle_tests;
