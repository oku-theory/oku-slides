//! Editing markdown → paragraphs: the inverse of `write.rs`, held to `ui/src/markdown.ts`.
//!
//! pulldown-cmark finds the links on a copy of each line of the same length,
//! where what the editing syntax lacks (code, HTML, entities, images) is made
//! inert. Emphases and highlights `==…==` are then resolved inside each link
//! text and outside them as `@lezer/markdown` does (`resolveMarkers`), with the
//! neighbour rules of `markdownHighlight.ts`: CommonMark's rule of three counts
//! what is left of a delimiter run, not its whole length. Every walk is a loop
//! over a heap stack: nesting depth never reaches the call stack.

use std::ops::Range;

use pulldown_cmark::{CowStr, Event, LinkType, Options, Parser, Tag, TagEnd};

use super::RichFault;
use super::write::{Class, class, is_space};
use crate::{HeadingLevel, ListKind, Paragraph, RICH_BYTES_MAX, Run, encode_link_url};

/// Paragraphs of an editing markdown text, one per line.
///
/// Markdown the editing syntax lacks stays literal text.
///
/// # Errors
///
/// [`RichFault::Size`] over [`RICH_BYTES_MAX`] bytes, checked before anything is read;
/// [`RichFault::Link`] for a link address the writer would encode;
/// [`RichFault::Highlight`] for a `{n}` color over 255 or longer than 3 digits.
pub fn markdown_to_paragraphs(text: &str) -> Result<Vec<Paragraph>, RichFault> {
    if text.len() > RICH_BYTES_MAX {
        return Err(RichFault::Size);
    }
    text.split('\n')
        .map(|line| {
            let (list, heading, len) = block_prefix(line);
            Ok(Paragraph { runs: markdown_to_runs(&line[len..])?, list, heading })
        })
        .collect()
}

/// A line's prefix, as `blockPrefix` (TS): `#` to `######` and a space, `- `, or `1. `.
fn block_prefix(line: &str) -> (Option<ListKind>, Option<HeadingLevel>, usize) {
    let hashes = line.bytes().take_while(|b| *b == b'#').count();
    if let Some(level) = u8::try_from(hashes).ok().and_then(HeadingLevel::new)
        && line[hashes..].starts_with(' ')
    {
        return (None, Some(level), hashes + 1);
    }
    if line.starts_with("- ") {
        return (Some(ListKind::Bullet), None, 2);
    }
    let digits = line.bytes().take_while(u8::is_ascii_digit).count();
    if digits > 0 && line[digits..].starts_with(". ") {
        return (Some(ListKind::Number), None, digits + 2);
    }
    (None, None, 0)
}

/// Bytes added before the line in the copy pulldown-cmark reads (one U+00A0).
const PAD: usize = 2;

/// Inline markdown of one line as runs; an empty line gives one empty run.
fn markdown_to_runs(line: &str) -> Result<Vec<Run>, RichFault> {
    let mut nodes = links(line)?;
    for id in 0..nodes.len() {
        if !matches!(nodes[id].kind, Kind::Literal) {
            resolve(line, &mut nodes, id)?;
        }
    }
    let mut out: Vec<Run> = Vec::new();
    let mut stack = vec![Frame { id: 0, next: 0, pos: nodes[0].content.start, format: Run::default() }];
    while let Some(frame) = stack.last_mut() {
        let node = &nodes[frame.id];
        let Some(&child) = node.children.get(frame.next) else {
            push_run(&mut out, &unescape(&line[frame.pos..node.content.end]), &frame.format);
            stack.pop();
            continue;
        };
        frame.next += 1;
        let child_node = &nodes[child];
        push_run(&mut out, &unescape(&line[frame.pos..child_node.outer.start]), &frame.format);
        frame.pos = child_node.outer.end;
        let mut format = frame.format.clone();
        match &child_node.kind {
            Kind::Literal => {
                push_run(&mut out, &line[child_node.outer.clone()], &format);
                continue;
            }
            Kind::Italic => format.italic = true,
            Kind::Bold => format.bold = true,
            // The innermost highlight wins.
            Kind::Highlight(color) => format.highlight = Some(*color),
            Kind::Link(url) => format.link = Some(url.clone()),
            Kind::Root => {}
        }
        stack.push(Frame { id: child, next: 0, pos: child_node.content.start, format });
    }
    if out.is_empty() {
        out.push(Run::plain(""));
    }
    Ok(out)
}

/// One node being walked: its next child and where its text resumes.
struct Frame {
    id: usize,
    next: usize,
    pos: usize,
    format: Run,
}

/// Appends `text` in `format`, merged into the last run when it has the same format.
fn push_run(out: &mut Vec<Run>, text: &str, format: &Run) {
    if text.is_empty() {
        return;
    }
    match out.last_mut() {
        Some(last)
            if last.bold == format.bold
                && last.italic == format.italic
                && last.link == format.link
                && last.highlight == format.highlight =>
        {
            last.t.push_str(text);
        }
        _ => out.push(Run { t: text.to_owned(), ..format.clone() }),
    }
}

/// Text with each `\` before ASCII punctuation taken out.
fn unescape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match chars.peek() {
            Some(&next) if c == '\\' && next.is_ascii_punctuation() => {
                out.push(next);
                chars.next();
            }
            _ => out.push(c),
        }
    }
    out
}

/// A construct of the line, in line offsets.
struct Node {
    kind: Kind,
    /// The whole construct, delimiters (and a highlight's `{n}`) included.
    outer: Range<usize>,
    /// Its text, between the delimiters.
    content: Range<usize>,
    /// Nested constructs, in order.
    children: Vec<usize>,
}

enum Kind {
    Root,
    Italic,
    Bold,
    Highlight(u8),
    Link(String),
    /// A link the writer never writes (a title, `<url>`, no address): literal text, as in TS.
    Literal,
}

/// The line and its links as pulldown-cmark finds them: node 0 is the whole
/// line, the others are its links, in order.
///
/// A bracket pair without an address (`[a]`, `[a][b]`) is a link for Lezer:
/// pulldown-cmark is told every reference exists, so it is one here too.
fn links(line: &str) -> Result<Vec<Node>, RichFault> {
    let mut nodes = vec![Node { kind: Kind::Root, outer: 0..line.len(), content: 0..line.len(), children: Vec::new() }];
    let copy = inert_copy(line);
    let any_reference = |_| Some((CowStr::Borrowed(""), CowStr::Borrowed("")));
    let mut parser =
        Parser::new_with_broken_link_callback(&copy, Options::empty(), Some(any_reference)).into_offset_iter();
    while let Some((event, range)) = parser.next() {
        let Event::Start(Tag::Link { link_type, title, .. }) = event else { continue };
        let span = range.start.saturating_sub(PAD)..range.end.saturating_sub(PAD);
        let found = if link_type == LinkType::Inline { inline_link(line, &span, &title)? } else { None };
        let (kind, content) = match found {
            Some((url, content)) => (Kind::Link(url), content),
            None => (Kind::Literal, span.clone()),
        };
        // Links do not nest: skip to this one's end.
        parser.by_ref().find(|(event, _)| matches!(event, Event::End(TagEnd::Link)));
        let id = nodes.len();
        nodes[0].children.push(id);
        nodes.push(Node { kind, outer: span, content, children: Vec::new() });
    }
    Ok(nodes)
}

/// The line padded with U+00A0 (no block construct, no edge trimming), each
/// character replaced by one of the same length and the class Lezer sees.
fn inert_copy(line: &str) -> String {
    let mut copy = String::with_capacity(line.len() + 2 * PAD);
    copy.push('\u{a0}');
    for c in line.chars() {
        copy.push(match c {
            // Code, HTML and autolinks, entities, images: not in the editing syntax.
            '`' | '<' | '&' | '!' => '%',
            // A line ending for CommonMark, a space for Lezer.
            '\r' => ' ',
            // A space for pulldown-cmark, a letter for Lezer.
            '\u{85}' => 'é',
            // A space for Lezer, not for pulldown-cmark.
            '\u{feff}' => '\u{2000}',
            // Lezer sees half a surrogate pair: neither space nor punctuation.
            c if c.len_utf8() == 4 => '\u{20000}',
            c => c,
        });
    }
    copy.push('\u{a0}');
    copy
}

/// Address and text of the inline link `[text](url)` spanning `outer`, or `None`
/// for one the writer never writes (a title, `<url>`, no address).
///
/// # Errors
///
/// [`RichFault::Link`] when [`encode_link_url`] would change the address.
fn inline_link(line: &str, outer: &Range<usize>, title: &str) -> Result<Option<(String, Range<usize>)>, RichFault> {
    let b = line.as_bytes();
    if !title.is_empty() || outer.end <= outer.start || b[outer.end - 1] != b')' {
        return Ok(None);
    }
    let blank = |c: u8| matches!(c, b' ' | b'\t');
    let escaped = |i: usize| b[outer.start..i].iter().rev().take_while(|&&c| c == b'\\').count() % 2 == 1;
    let mut end = outer.end - 1;
    while end > outer.start && blank(b[end - 1]) {
        end -= 1;
    }
    let (mut start, mut depth) = (end, 0usize);
    while start > outer.start {
        let c = b[start - 1];
        if blank(c) || (c == b'(' && depth == 0 && !escaped(start - 1)) {
            break;
        }
        if c == b'(' && !escaped(start - 1) {
            depth -= 1;
        } else if c == b')' && !escaped(start - 1) {
            depth += 1;
        }
        start -= 1;
    }
    let mut paren = start;
    while paren > outer.start && blank(b[paren - 1]) {
        paren -= 1;
    }
    let opens = paren >= outer.start + 2 && b[paren - 1] == b'(' && b[paren - 2] == b']';
    let url = &line[start..end];
    if !opens || url.is_empty() || url.starts_with('<') {
        return Ok(None);
    }
    if encode_link_url(url) != url {
        return Err(RichFault::Link);
    }
    Ok(Some((url.to_owned(), outer.start + 1..paren - 2)))
}

/// A delimiter run: `*`, `_` or `==`.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Mark {
    Star,
    Underscore,
    Highlight,
}

/// A delimiter run not yet paired, as Lezer's `InlineDelimiter`.
#[derive(Clone, Copy)]
struct Delimiter {
    mark: Mark,
    from: usize,
    to: usize,
    open: bool,
    close: bool,
}

impl Delimiter {
    fn len(self) -> usize {
        self.to - self.from
    }
}

/// A container's content in order; text lies between the parts.
#[derive(Clone, Copy)]
enum Part {
    Delimiter(Delimiter),
    Node(usize),
}

/// Pairs the delimiters of node `id` (the line or a link text) as Lezer's
/// `resolveMarkers`: each closer, left to right, takes the nearest opener of its
/// kind; delimiters left between them become text. Node `id`'s children become
/// the constructs found, in order.
fn resolve(line: &str, nodes: &mut Vec<Node>, id: usize) -> Result<(), RichFault> {
    let mut parts: Vec<Option<Part>> = Vec::new();
    let mut pos = nodes[id].content.start;
    for &child in &nodes[id].children {
        delimiters(line, pos..nodes[child].outer.start, &mut parts);
        parts.push(Some(Part::Node(child)));
        pos = nodes[child].outer.end;
    }
    delimiters(line, pos..nodes[id].content.end, &mut parts);
    let mut i = 0;
    while i < parts.len() {
        let Some(Part::Delimiter(close)) = parts[i].filter(|p| matches!(p, Part::Delimiter(d) if d.close)) else {
            i += 1;
            continue;
        };
        let opener = (0..i).rev().find_map(|j| match parts[j] {
            Some(Part::Delimiter(open)) if pairs(open, close) => Some((j, open)),
            _ => None,
        });
        let Some((j, open)) = opener else {
            i += 1;
            continue;
        };
        let children: Vec<usize> = parts[j + 1..i]
            .iter_mut()
            .filter_map(|p| match p.take() {
                Some(Part::Node(n)) => Some(n),
                _ => None,
            })
            .collect();
        let (kind, outer, content, left, right) = if close.mark == Mark::Highlight {
            let (color, end) = color_after(line, close.to)?;
            (Kind::Highlight(color), open.from..end, open.to..close.from, None, None)
        } else {
            // What both runs have, up to two, is used; the rest stays a delimiter.
            let size = open.len().min(close.len()).min(2);
            let (start, end) = (open.to - size, close.from + size);
            let kind = if size == 1 { Kind::Italic } else { Kind::Bold };
            let left = (open.from != start).then_some(Delimiter { to: start, ..open });
            let right = (close.to != end).then_some(Delimiter { from: end, ..close });
            (kind, start..end, start + size..end - size, left, right)
        };
        parts[j] = left.map(Part::Delimiter);
        parts[i] = Some(Part::Node(nodes.len()));
        nodes.push(Node { kind, outer, content, children });
        if let Some(right) = right {
            parts.insert(i + 1, Some(Part::Delimiter(right)));
        }
        i += 1;
    }
    nodes[id].children = parts
        .into_iter()
        .filter_map(|p| match p {
            Some(Part::Node(n)) => Some(n),
            _ => None,
        })
        .collect();
    Ok(())
}

/// Whether `open` can open what `close` closes. Emphases follow CommonMark's
/// rule of three on the runs' remaining lengths, as Lezer does.
fn pairs(open: Delimiter, close: Delimiter) -> bool {
    let emphasis = close.mark != Mark::Highlight;
    let three = (open.len() + close.len()).is_multiple_of(3)
        && !(open.len().is_multiple_of(3) && close.len().is_multiple_of(3));
    open.open && open.mark == close.mark && !(emphasis && (close.open || open.close) && three)
}

/// Appends the delimiters of a text gap: `*` and `_` runs with Lezer's flanking
/// rules, `==` with those of `markdownHighlight.ts` (none in a run of three `=`,
/// an escaped `\=` before one not counted); escapes are skipped.
fn delimiters(line: &str, gap: Range<usize>, parts: &mut Vec<Option<Part>>) {
    let b = line.as_bytes();
    let before = |i: usize| line[..i].chars().next_back();
    let after = |i: usize| line[i..].chars().next();
    let mut i = gap.start;
    while i < gap.end {
        match b[i] {
            b'\\' if i + 1 < gap.end && b[i + 1].is_ascii_punctuation() => i += 2,
            c @ (b'*' | b'_') => {
                let to = i + b[i..gap.end].iter().take_while(|&&x| x == c).count();
                let (cb, ca) = (class(before(i)), class(after(to)));
                let (s_before, p_before) = (cb == Class::Space, cb == Class::Punct);
                let (s_after, p_after) = (ca == Class::Space, ca == Class::Punct);
                let left = !s_after && (!p_after || s_before || p_before);
                let right = !s_before && (!p_before || s_after || p_after);
                let star = c == b'*';
                let mark = if star { Mark::Star } else { Mark::Underscore };
                let open = left && (star || !right || p_before);
                let close = right && (star || !left || p_after);
                parts.push(Some(Part::Delimiter(Delimiter { mark, from: i, to, open, close })));
                i = to;
            }
            b'=' if i + 1 < gap.end && b[i + 1] == b'=' => {
                let equals_before = i >= 1 && b[i - 1] == b'=' && !(i >= 2 && b[i - 2] == b'\\');
                if equals_before || b.get(i + 2) == Some(&b'=') {
                    i += 1;
                    continue;
                }
                let open = !after(i + 2).is_none_or(is_space);
                let close = !before(i).is_none_or(is_space);
                parts.push(Some(Part::Delimiter(Delimiter { mark: Mark::Highlight, from: i, to: i + 2, open, close })));
                i += 2;
            }
            _ => i += 1,
        }
    }
}

/// The `{n}` color at `at` (1 without one) and where the highlight ends.
///
/// # Errors
///
/// [`RichFault::Highlight`] for more than 3 digits or a value over 255.
fn color_after(line: &str, at: usize) -> Result<(u8, usize), RichFault> {
    let b = line.as_bytes();
    let digits = b.get(at + 1..).map_or(0, |rest| rest.iter().take_while(|c| c.is_ascii_digit()).count());
    let braced = b.get(at) == Some(&b'{') && digits > 0 && b.get(at + 1 + digits) == Some(&b'}');
    if !braced {
        return Ok((1, at));
    }
    let number = &line[at + 1..at + 1 + digits];
    let color = (digits <= 3).then(|| number.parse::<u8>().ok()).flatten().ok_or(RichFault::Highlight)?;
    Ok((color, at + digits + 2))
}

#[cfg(test)]
#[path = "read_tests.rs"]
mod read_tests;
