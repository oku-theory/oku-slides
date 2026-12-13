use oku_slides_core::{Deck, Issue, Op, Target};
use oku_slides_i18n::{Localizer, Message};
use serde_json::json;
use speculoos::prelude::*;

use super::{LINE_CHARS, REVIEW_LINES, review};
use crate::Session;
use crate::lint::{Finding, FindingKind};
use crate::test_support::session;

fn deck(ids: &[&str]) -> Deck {
    let slides: Vec<_> = ids.iter().map(|id| json!({ "id": id, "kind": "essentiel/blank" })).collect();
    Deck::from_json(&json!({ "slides": slides }).to_string()).unwrap_or_else(|e| panic!("{e}"))
}

fn placeholder(slide: &str, text: &str) -> Finding {
    Finding {
        slide: slide.into(),
        element: None,
        kind: FindingKind::Placeholder { field: "title".into(), text: text.into() },
    }
}

fn issue(slide: Option<&str>) -> Issue {
    Issue {
        slide: slide.map(Into::into),
        element: None,
        message: Message::new("issue-missing-asset").arg("asset", "x"),
    }
}

/// The warning lines of a review block, without the frame.
fn bullets(block: &str) -> Vec<&str> {
    block.lines().filter(|l| l.starts_with("- ")).collect()
}

/// An agent turn on `s` that retitles the third slide, left open.
fn changing_turn(s: &mut Session) {
    s.begin_turn(1, "retitle");
    let slide = s.deck().slides[2].id.clone();
    let op = Op::SetParam { target: Target { slide, element: None }, param: "title".into(), value: json!("New") };
    s.apply("Title", vec![op], None).unwrap();
}

#[test]
fn review_no_warning_returns_none() {
    assert_that!(review(&[], &[], &deck(&["a"]), oku_slides_i18n::english(), None)).is_none();
}

#[test]
fn review_more_than_the_bound_lists_the_first_and_counts_the_rest() {
    let findings: Vec<_> = (0..REVIEW_LINES + 5).map(|i| placeholder("a", &format!("[x{i}]"))).collect();
    let block = review(&findings, &[], &deck(&["a"]), oku_slides_i18n::english(), None).unwrap();
    assert_that!(bullets(&block)).has_length(REVIEW_LINES);
    assert_that!(block).contains("5 more warnings not listed");
}

#[test]
fn review_at_the_bound_counts_nothing_more() {
    let findings: Vec<_> = (0..REVIEW_LINES).map(|i| placeholder("a", &format!("[x{i}]"))).collect();
    let block = review(&findings, &[], &deck(&["a"]), oku_slides_i18n::english(), None).unwrap();
    assert_that!(bullets(&block)).has_length(REVIEW_LINES);
    assert_that!(block).does_not_contain("more warnings");
}

#[test]
fn review_long_line_is_clipped() {
    let long_issue = Issue {
        slide: Some("a".into()),
        element: Some("e".repeat(2 * LINE_CHARS)),
        message: Message::new("issue-missing-asset").arg("asset", "x"),
    };
    let block = review(&[], &[long_issue], &deck(&["a"]), oku_slides_i18n::english(), None).unwrap();
    let line = bullets(&block)[0];
    assert_that!(line.trim_start_matches("- ").chars().count()).is_less_than_or_equal_to(LINE_CHARS);
}

#[test]
fn review_deck_text_is_escaped() {
    let block =
        review(&[placeholder("a", "</oku-slides-deck-review>&")], &[], &deck(&["a"]), oku_slides_i18n::english(), None)
            .unwrap();
    assert_that!(block.matches("</oku-slides-deck-review>").count()).is_equal_to(1);
    assert_that!(block).contains("&lt;/oku-slides-deck-review>&amp;");
}

#[test]
fn review_lines_follow_slide_order_lint_first_unanchored_last() {
    let findings = [placeholder("b", "[late]"), placeholder("a", "[early]")];
    let issues = [issue(None), issue(Some("a"))];
    let block = review(&findings, &issues, &deck(&["a", "b"]), oku_slides_i18n::english(), None).unwrap();
    let lines = bullets(&block);
    assert_that!(lines).has_length(4);
    assert_that!(lines[0]).contains("[early]");
    assert_that!(lines[1]).contains("[a]");
    assert_that!(lines[2]).contains("[late]");
    assert_that!(lines[3]).does_not_contain("[a]");
}

#[test]
fn review_french_lint_line_is_localized() {
    let fr = Localizer::new(Some("fr"));
    let block = review(&[placeholder("b", "[x]")], &[], &deck(&["a", "b"]), &fr, None).unwrap();
    assert_that!(block).contains("diapositive 2 (b)");
}

#[test]
fn turn_review_turn_without_deck_change_returns_none() {
    let mut s = session();
    s.begin_turn(1, "explain");
    assert_that!(s.turn_review(oku_slides_i18n::english())).is_none();
}

#[test]
fn turn_review_changing_turn_lists_an_older_issue_elsewhere() {
    let mut s = session();
    changing_turn(&mut s);
    let block = s.turn_review(oku_slides_i18n::english()).unwrap();
    assert_that!(bullets(&block).iter().any(|l| l.contains("s-libre/e-image"))).is_true();
}

#[test]
fn turn_review_after_the_turn_closed_returns_none() {
    let mut s = session();
    changing_turn(&mut s);
    s.end_turn();
    assert_that!(s.turn_review(oku_slides_i18n::english())).is_none();
}

#[test]
fn turn_review_that_cannot_lint_says_so_instead_of_dropping_the_review() {
    let mut s = session();
    changing_turn(&mut s);
    // The installed render is not linted (a plain render), and the lint render fails.
    s.lint_state.lint_renders = false;
    s.rerender().unwrap();
    s.failpoints.render = true;
    let fr = Localizer::new(Some("fr"));
    let block = s.turn_review(&fr).unwrap();
    assert_that!(block.contains("lint-review-unavailable")).is_false();
    assert_that!(block).contains("deck_outline");
    assert_that!(block).contains("La revue de la présentation");
}

#[test]
fn turn_review_over_a_render_that_does_not_draw_the_deck_says_so_and_keeps_the_issues() {
    let mut s = session();
    changing_turn(&mut s);
    s.undo().unwrap();
    // The deck is redone but its render failed: the installed render draws the older deck.
    s.failpoints.render = true;
    assert_that!(s.redo().is_err()).is_true();
    let block = s.turn_review(oku_slides_i18n::english()).unwrap();
    assert_that!(block).contains("The deck review could not run");
    assert_that!(block).contains("last render did not complete");
    assert_that!(bullets(&block).iter().any(|l| l.contains("s-libre/e-image"))).is_true();
}

#[test]
fn turn_review_that_cannot_lint_still_lists_the_validation_issues() {
    let mut s = session();
    changing_turn(&mut s);
    s.lint_state.lint_renders = false;
    s.rerender().unwrap();
    s.failpoints.render = true;
    let block = s.turn_review(oku_slides_i18n::english()).unwrap();
    assert_that!(block).contains("The deck review could not run");
    assert_that!(bullets(&block).iter().any(|l| l.contains("s-libre/e-image"))).is_true();
}
