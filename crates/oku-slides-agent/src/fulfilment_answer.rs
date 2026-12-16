//! The fulfilment judge's prompt and answer: pure text in, a [`Judgement`] out.
//!
//! The prompt holds only the tagged request and outline, already escaped by the session; the
//! instructions are the session's system prompt. The answer is untrusted: one JSON object, alone
//! or inside one fenced block, read through a closed wire shape and cut at [`FULFILMENT_ITEMS`].

use oku_slides_session::{FulfilmentInput, Judgement, Missing};
use serde::Deserialize;
use snafu::{Backtrace, Snafu};

/// The most items one judgement brings to the review.
pub(crate) const FULFILMENT_ITEMS: usize = 6;

/// The longest answer read, in characters: past it the judgement is invalid.
pub(crate) const ANSWER_CHARS: usize = 16_384;

/// A fence line's start in a Markdown answer.
const FENCE: &str = "```";

/// Why an answer is not a judgement; never carries the model's text.
#[derive(Debug, Snafu)]
pub(crate) enum BadAnswer {
    /// Not the expected JSON (prose, another shape, an unknown or missing key).
    #[snafu(display("the fulfilment answer is not the expected json (line {line}, column {column})"))]
    Json { line: usize, column: usize, backtrace: Backtrace },
    /// More than one fenced block, or one left open.
    #[snafu(display("the fulfilment answer has {fences} fence lines, not one block"))]
    Fences { fences: usize, backtrace: Backtrace },
}

/// The answer's wire shape: nothing else is accepted.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Answer {
    missing: Vec<AnswerItem>,
}

/// One item of the answer.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct AnswerItem {
    item: String,
    #[serde(rename = "where")]
    place: String,
    why: String,
}

/// The judge's user prompt: the request and the outline between their tags, nothing else.
pub(crate) fn fulfilment_prompt(input: &FulfilmentInput) -> String {
    format!(
        "<oku-slides-request>{}</oku-slides-request>\n<oku-slides-outline>{}</oku-slides-outline>",
        input.request, input.outline
    )
}

/// The judgement in `text`: [`Judgement::Found`] (never empty, the first [`FULFILMENT_ITEMS`]) or
/// [`Judgement::Nothing`] for an empty list.
pub(crate) fn parse_answer(text: &str) -> Result<Judgement, BadAnswer> {
    let json = unfenced(text)?;
    let answer: Answer =
        serde_json::from_str(json).map_err(|e| JsonSnafu { line: e.line(), column: e.column() }.build())?;
    let missing: Vec<Missing> = answer
        .missing
        .into_iter()
        .take(FULFILMENT_ITEMS)
        .map(|i| Missing { item: i.item, place: i.place, why: i.why })
        .collect();
    Ok(if missing.is_empty() { Judgement::Nothing } else { Judgement::Found(missing) })
}

/// The JSON of `text`: the inside of its one fenced block, or the whole text without a fence.
fn unfenced(text: &str) -> Result<&str, BadAnswer> {
    let fences: Vec<usize> = line_starts(text).filter(|&at| text[at..].trim_start().starts_with(FENCE)).collect();
    match fences.as_slice() {
        [] => Ok(text.trim()),
        [open, close] => {
            // The block starts after its opening line (` ```json ` included).
            let body = text[*open..*close].split_once('\n').map_or("", |(_, rest)| rest);
            Ok(body.trim())
        }
        other => FencesSnafu { fences: other.len() }.fail(),
    }
}

/// The byte offset of each line's start in `text`.
fn line_starts(text: &str) -> impl Iterator<Item = usize> + '_ {
    std::iter::once(0).chain(text.match_indices('\n').map(|(at, _)| at + 1)).filter(move |&at| at < text.len())
}

#[cfg(test)]
#[path = "fulfilment_answer_tests.rs"]
mod fulfilment_answer_tests;
