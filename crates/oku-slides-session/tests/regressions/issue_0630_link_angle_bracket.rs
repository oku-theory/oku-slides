//! t-630: a link address starting with `<` was written `[a](<x)`, which
//! CommonMark reads as an unclosed angle destination; an address ending with
//! `\` was written `[a](x\)`, where `\)` does not close the destination.
//! The leading `<` and every `\` are now encoded (`%3C`, `%5C`).

use oku_slides_core::{Paragraph, Run, paragraphs_to_markdown};
use speculoos::prelude::*;

fn linked(url: &str) -> String {
    let run = Run { link: Some(url.into()), ..Run::plain("a") };
    paragraphs_to_markdown(&[Paragraph { runs: vec![run], list: None, heading: None }])
}

#[test]
fn link_starting_with_angle_bracket_encodes_it() {
    assert_that!(linked("<x")).is_equal_to("[a](%3Cx)".to_owned());
}

#[test]
fn link_ending_with_backslash_encodes_it() {
    assert_that!(linked("x\\")).is_equal_to("[a](x%5C)".to_owned());
}
