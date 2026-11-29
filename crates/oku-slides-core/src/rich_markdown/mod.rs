//! Rich text as editing markdown, both ways: [`paragraphs_to_markdown`] writes it,
//! [`markdown_to_paragraphs`] reads it back.
//!
//! One paragraph per line; `#` to `######`, `- ` and `1. ` prefixes; inline `**bold**`,
//! `*italic*`, `[text](url)`, `==highlight==` with an optional `{n}` color, `\` escapes.
//! The UI reads the same markdown with `@lezer/markdown` (`ui/src/markdown.ts`); the shared
//! corpora `fixtures/markdown.json` and `fixtures/markdown-corpus.json` hold both to one result.

mod read;
mod write;

pub use read::markdown_to_paragraphs;
pub use write::paragraphs_to_markdown;

/// Why a rich markdown text is refused by [`markdown_to_paragraphs`].
///
/// Markdown the editing syntax lacks is never a fault: it is kept as literal text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum RichFault {
    /// A link address the writer would not write as is (see [`crate::encode_link_url`]).
    Link,
    /// A highlight color `{n}` over 255 or longer than 3 digits.
    Highlight,
    /// The text is over [`crate::RICH_BYTES_MAX`] bytes.
    Size,
}

impl RichFault {
    /// Value of the `$reason` argument of `rich-markdown-invalid`.
    #[must_use]
    pub fn reason(self) -> &'static str {
        match self {
            RichFault::Link => "link",
            RichFault::Highlight => "highlight",
            RichFault::Size => "size",
        }
    }
}

impl std::fmt::Display for RichFault {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.reason())
    }
}
