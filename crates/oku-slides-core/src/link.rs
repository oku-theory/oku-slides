//! Link destinations written into Markdown.

/// `url` encoded as an inline Markdown link destination: a leading `<` would open an angle
/// destination (`%3C`), and a `\` would escape the closing parenthesis (`%5C`); spaces and
/// parentheses are percent-encoded too.
///
/// Mirrored by `encodeLink` in `ui/src`; the editor's inline writer and the knowledge
/// extractor both call it.
#[must_use]
pub fn encode_link_url(url: &str) -> String {
    let url = url.replace(' ', "%20").replace('(', "%28").replace(')', "%29").replace('\\', "%5C");
    match url.strip_prefix('<') {
        Some(rest) => format!("%3C{rest}"),
        None => url,
    }
}

/// Whether `link` has a scheme the deck may carry: web and mail, nothing that runs.
///
/// Mirrored by the scheme test of the run renderer in `typst/oku-slides/src/content.typ`, which
/// makes only such links clickable.
pub(crate) fn is_safe_link(link: &str) -> bool {
    let lower = link.to_ascii_lowercase();
    ["http://", "https://", "mailto:"].iter().any(|scheme| lower.starts_with(scheme))
}

#[cfg(test)]
#[path = "link_tests.rs"]
mod link_tests;
