//! The pieces every HTML report is made of: escaping, the page shell and picture figures.
//!
//! The reports show text the agent and the judge produced, which is untrusted: every text and
//! attribute value goes through [`escape`], picture addresses are built only by [`rel_url`] from
//! plain relative names, and the page allows no script and no external URL.

use std::fmt::Write as _;
use std::path::{Component, Path};

use oku_slides_i18n::Localizer;

/// The stylesheet, inline in every page.
const CSS: &str = include_str!("report.css");

/// The policy of every page: nothing, except pictures from the page's own folder or `file:`, and
/// inline styles. No script source is listed, so none runs.
const CSP: &str = "default-src 'none'; img-src 'self' file:; style-src 'unsafe-inline'";

/// Appends formatted text to a `String`, which cannot fail.
macro_rules! put {
    ($out:expr, $($arg:tt)*) => {{
        use std::fmt::Write as _;
        let _ = write!($out, $($arg)*);
    }};
}
pub(crate) use put;

/// `text` safe as HTML text or as a double or single quoted attribute value.
pub(crate) fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            other => out.push(other),
        }
    }
    out
}

/// The message `key` in `l`, as HTML text.
pub(crate) fn t(l: &Localizer, key: &str) -> String {
    escape(&l.tr(key))
}

/// The message `key` in `l` with `args`, as HTML text.
pub(crate) fn tw(l: &Localizer, key: &str, args: &[(&str, &str)]) -> String {
    let args: Vec<_> = args.iter().map(|(name, value)| (*name, (*value).into())).collect();
    escape(&l.tr_with(key, &args))
}

/// A complete page in the language of `l`: `body` (already HTML) under `title` (text), with the
/// policy and the stylesheet.
#[must_use]
pub fn page(title: &str, body: &str, l: &Localizer) -> String {
    format!(
        "<!doctype html>\n<html lang=\"{}\">\n<head>\n<meta charset=\"utf-8\">\n\
         <meta http-equiv=\"Content-Security-Policy\" content=\"{CSP}\">\n\
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n\
         <title>{}</title>\n<style>\n{CSS}</style>\n</head>\n<body>\n{body}</body>\n</html>\n",
        escape(l.locale()),
        escape(title)
    )
}

/// `path` as a relative URL, each name percent-encoded; `None` when it is not plain.
///
/// Refused: an absolute path, an empty one, `.`, a name that is not UTF-8, and `..` unless
/// `allow_parent` (a report beside the folders of the runs it compares).
pub(crate) fn rel_url(path: &Path, allow_parent: bool) -> Option<String> {
    let mut names = Vec::new();
    for component in path.components() {
        match component {
            Component::Normal(name) => names.push(encode(name.to_str()?)),
            Component::ParentDir if allow_parent => names.push("..".to_owned()),
            _ => return None,
        }
    }
    if names.is_empty() { None } else { Some(names.join("/")) }
}

/// `name` with every byte but ASCII letters, digits, `-`, `_` and `.` percent-encoded.
fn encode(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    for byte in name.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.') {
            out.push(char::from(byte));
        } else {
            let _ = write!(out, "%{byte:02X}");
        }
    }
    out
}

/// One thumbnail with its caption; `src` is `None` when the picture's name is not plain.
pub(crate) fn figure(src: Option<&str>, caption: &str, changed: bool, l: &Localizer) -> String {
    let caption_raw = caption;
    let caption = escape(caption);
    if let Some(src) = src {
        let class = if changed { "shot changed" } else { "shot" };
        format!(
            "<figure class=\"{class}\"><img src=\"{}\" alt=\"{caption}\" loading=\"lazy\"><figcaption>{caption}</figcaption></figure>",
            escape(src)
        )
    } else {
        let text = tw(l, "replay-report-picture-unavailable", &[("caption", caption_raw)]);
        format!("<figure class=\"shot missing\"><figcaption>{text}</figcaption></figure>")
    }
}

#[cfg(test)]
#[path = "html_tests.rs"]
mod html_tests;
