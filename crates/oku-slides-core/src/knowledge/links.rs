//! The links of a knowledge bundle that name no file of its export.
//!
//! Every link and image target of a file's body is classified as the UI's `resolveLink` does
//! (`ui/src/knowledge/knowledgeLinks.ts`): a scheme is external or inert; a protocol-relative or
//! UNC target, an encoded `.` or `/`, a malformed escape, a control character, a backslash or a
//! climb above the root is inert; anything else resolves to a bundle path. Only a resolved path
//! that names no file of the [`OkfBundle`] is broken. Targets are untrusted: nothing is fetched.

use std::collections::BTreeMap;

use pulldown_cmark::{Event, LinkType, Parser, Tag};

use super::{KnowledgeFile, KnowledgePath, OkfBundle, split};
use crate::validate::Issue;

/// The reason of a resolved path that names nothing.
const MISSING: &str = "missing";

/// One issue per distinct (file, target) pair of `knowledge` whose target names no file of
/// `bundle`, its export, ordered by file path then target. The frontmatter is not read.
#[must_use]
pub fn broken_links(knowledge: &BTreeMap<String, KnowledgeFile>, bundle: &OkfBundle) -> Vec<Issue> {
    let mut broken: BTreeMap<(&str, String), &'static str> = BTreeMap::new();
    for file in knowledge.values() {
        let body = split(&file.text).map_or(file.text.as_str(), |(_, body)| body);
        for event in Parser::new(body) {
            let dest = match event {
                // An email autolink's destination is an address, never a bundle path.
                Event::Start(Tag::Link { link_type, dest_url, .. }) if link_type != LinkType::Email => dest_url,
                Event::Start(Tag::Image { dest_url, .. }) => dest_url,
                _ => continue,
            };
            let Some(target) = resolve(&dest, &file.path) else { continue };
            if let Some(reason) = absence(bundle, &target) {
                broken.entry((file.path.as_str(), target)).or_insert(reason);
            }
        }
    }
    broken.into_iter().map(|((path, target), reason)| Issue::knowledge_link_broken(path, &target, reason)).collect()
}

/// Why `target`, a resolved bundle path, names no file of `bundle`; `None` when it names one.
///
/// A target [`KnowledgePath::parse`] refuses (the root `/`, an uppercase letter or a space) gets
/// `Err` there: no file of the bundle can have it, so it is `missing`, like a folder (`/t`), as
/// the UI's `resolveLink` shows both. Assets are exported only where an image cites them, so a
/// plain link to an asset no image cites is `missing` too; a path some image put in `left_out`
/// takes that reason, whoever links to it.
fn absence(bundle: &OkfBundle, target: &str) -> Option<&'static str> {
    let Ok(path) = KnowledgePath::parse(target) else { return Some(MISSING) };
    if bundle.files.contains_key(&path) {
        return None;
    }
    Some(bundle.left_out.get(&path).map_or(MISSING, |left| left.key()))
}

/// An ASCII control or space.
fn is_blank(c: char) -> bool {
    matches!(c, '\0'..=' ' | '\u{7f}')
}

/// The bundle path the destination `dest` (escapes and entities already decoded) of the file at
/// `from` names; `None` for a scheme or an inert target.
fn resolve(dest: &str, from: &str) -> Option<String> {
    let cleaned: String = dest.trim_matches(is_blank).chars().filter(|c| !matches!(c, '\t' | '\n' | '\r')).collect();
    // Blanks are dropped to find a scheme, so `java\tscript:` reads as `javascript:`.
    let squeezed: String = cleaned.chars().filter(|&c| !is_blank(c)).collect();
    if has_scheme(&squeezed) {
        return None;
    }
    bundle_path(&cleaned, from)
}

/// Is there a `:` before the first `/`, `?` or `#`?
fn has_scheme(target: &str) -> bool {
    let Some(colon) = target.find(':') else { return false };
    target.find(['/', '?', '#']).is_none_or(|stop| colon < stop)
}

/// A scheme-less `target` resolved against `from`'s directory; `None` when inert.
fn bundle_path(target: &str, from: &str) -> Option<String> {
    if target.starts_with("//") || target.starts_with('\\') {
        return None;
    }
    let raw = target.split(['?', '#']).next().unwrap_or_default();
    // An encoded dot or slash would hide a `..` or a separator from the checks below.
    let lower = raw.to_ascii_lowercase();
    if lower.contains("%2e") || lower.contains("%2f") {
        return None;
    }
    let decoded = percent_decode(raw)?;
    if decoded.chars().any(|c| matches!(c, '\0'..='\u{1f}' | '\u{7f}' | '\\')) {
        return None;
    }
    // A bare `#part` or `?query` points at the file itself.
    if decoded.is_empty() {
        return Some(from.to_owned());
    }
    let mut parts: Vec<&str> = if decoded.starts_with('/') {
        Vec::new()
    } else {
        let dir = from.rsplit_once('/').map_or("", |(dir, _)| dir);
        dir.split('/').filter(|segment| !segment.is_empty()).collect()
    };
    for segment in decoded.split('/') {
        match segment {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            other => parts.push(other),
        }
    }
    Some(format!("/{}", parts.join("/")))
}

/// `raw` with its `%XX` escapes decoded as UTF-8; `None` on a malformed escape or invalid UTF-8.
///
/// It mirrors the UI's `decodeURIComponent`, which throws where this returns `None`, so that a
/// link resolves to the path the UI opens. The asset scan (`assets.rs`) decodes nothing instead:
/// it refuses any `%`, since the import writes plain asset paths and an image is only exported
/// under a path it can match byte for byte.
fn percent_decode(raw: &str) -> Option<String> {
    let bytes = raw.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while let Some(&byte) = bytes.get(at) {
        if byte == b'%' {
            let digit = |i: usize| bytes.get(i).and_then(|&d| char::from(d).to_digit(16));
            out.push(u8::try_from(digit(at + 1)? * 16 + digit(at + 2)?).ok()?);
            at += 3;
        } else {
            out.push(byte);
            at += 1;
        }
    }
    String::from_utf8(out).ok()
}

#[cfg(test)]
#[path = "links_tests.rs"]
mod links_tests;
