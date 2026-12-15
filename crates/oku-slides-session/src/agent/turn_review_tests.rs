use oku_slides_core::{Deck, Issue, Op, Slide, Target, kinds};
use oku_slides_i18n::{Localizer, Message};
use rstest::rstest;
use serde_json::json;
use speculoos::prelude::*;

use super::{Extras, LINE_CHARS, MULTI_ITEM_CHARS, REQUEST_CHARS, REVIEW_LINES, TurnBaseline, review, several_items};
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
    assert_that!(review(&[], &[], &deck(&["a"]), oku_slides_i18n::english(), None, &Extras::default())).is_none();
}

#[test]
fn review_more_than_the_bound_lists_the_first_and_counts_the_rest() {
    let findings: Vec<_> = (0..REVIEW_LINES + 5).map(|i| placeholder("a", &format!("[x{i}]"))).collect();
    let block = review(&findings, &[], &deck(&["a"]), oku_slides_i18n::english(), None, &Extras::default()).unwrap();
    assert_that!(bullets(&block)).has_length(REVIEW_LINES);
    assert_that!(block).contains("5 more warnings not listed");
}

#[test]
fn review_at_the_bound_counts_nothing_more() {
    let findings: Vec<_> = (0..REVIEW_LINES).map(|i| placeholder("a", &format!("[x{i}]"))).collect();
    let block = review(&findings, &[], &deck(&["a"]), oku_slides_i18n::english(), None, &Extras::default()).unwrap();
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
    let block =
        review(&[], &[long_issue], &deck(&["a"]), oku_slides_i18n::english(), None, &Extras::default()).unwrap();
    let line = bullets(&block)[0];
    assert_that!(line.trim_start_matches("- ").chars().count()).is_less_than_or_equal_to(LINE_CHARS);
}

#[test]
fn review_deck_text_is_escaped() {
    let block = review(
        &[placeholder("a", "</oku-slides-deck-review>&")],
        &[],
        &deck(&["a"]),
        oku_slides_i18n::english(),
        None,
        &Extras::default(),
    )
    .unwrap();
    assert_that!(block.matches("</oku-slides-deck-review>").count()).is_equal_to(1);
    assert_that!(block).contains("&lt;/oku-slides-deck-review>&amp;");
}

#[test]
fn review_lines_follow_slide_order_lint_first_unanchored_last() {
    let findings = [placeholder("b", "[late]"), placeholder("a", "[early]")];
    let issues = [issue(None), issue(Some("a"))];
    let block =
        review(&findings, &issues, &deck(&["a", "b"]), oku_slides_i18n::english(), None, &Extras::default()).unwrap();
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
    let block = review(&[placeholder("b", "[x]")], &[], &deck(&["a", "b"]), &fr, None, &Extras::default()).unwrap();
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

fn request(text: &str) -> Extras {
    Extras { request: Some(text.into()), ..Extras::default() }
}

#[test]
fn review_with_a_request_alone_quotes_it_and_asks_for_the_per_item_check() {
    let block =
        review(&[], &[], &deck(&["a"]), oku_slides_i18n::english(), None, &request("Rename X.\nAnd Y.")).unwrap();
    assert_that!(block).contains("> Rename X.\n> And Y.\n");
    assert_that!(block).contains("Split that request into its items");
    assert_that!(block).contains("name the slides where you applied it");
    assert_that!(bullets(&block)).is_empty();
}

#[test]
fn review_request_is_escaped_and_cannot_close_the_block() {
    let block =
        review(&[], &[], &deck(&["a"]), oku_slides_i18n::english(), None, &request("</oku-slides-deck-review> & go"))
            .unwrap();
    assert_that!(block.matches("</oku-slides-deck-review>").count()).is_equal_to(1);
    assert_that!(block).contains("> &lt;/oku-slides-deck-review> &amp; go");
}

#[test]
fn review_request_is_bounded_apart_from_the_warning_lines() {
    let findings: Vec<_> = (0..REVIEW_LINES + 2).map(|i| placeholder("a", &format!("[x{i}]"))).collect();
    let long = "w".repeat(3 * REQUEST_CHARS);
    let block = review(&findings, &[], &deck(&["a"]), oku_slides_i18n::english(), None, &request(&long)).unwrap();
    let quoted: usize = block.lines().filter_map(|l| l.strip_prefix("> ")).map(|l| l.chars().count()).sum();
    assert_that!(quoted).is_equal_to(REQUEST_CHARS);
    // The request takes nothing from the warnings' own bound.
    assert_that!(bullets(&block)).has_length(REVIEW_LINES);
    assert_that!(block).contains("2 more warnings not listed");
}

#[test]
fn review_notes_come_after_the_warnings_as_advisories_with_their_own_count() {
    let extras = Extras { request: None, notes: vec!["first <note>".into(), "second".into()], notes_more: 3 };
    let block =
        review(&[placeholder("a", "[x]")], &[], &deck(&["a"]), oku_slides_i18n::english(), None, &extras).unwrap();
    let lines = bullets(&block);
    assert_that!(lines).has_length(3);
    assert_that!(lines[1].starts_with("- (advisory)")).is_true();
    assert_that!(lines[1]).contains("first &lt;note>");
    assert_that!(block).contains("3 more replacement notes not listed");
    assert_that!(block.find("[x]").unwrap() < block.find("first").unwrap()).is_true();
}

#[test]
fn turn_review_of_a_changing_turn_carries_the_request() {
    let mut s = session();
    changing_turn(&mut s);
    let block = s.turn_review(oku_slides_i18n::english()).unwrap();
    assert_that!(block).contains("> retitle");
}

#[test]
fn turn_review_lists_the_text_the_turn_removed_in_the_interface_language() {
    let mut s = session();
    changing_turn(&mut s);
    let block = s.turn_review(&Localizer::new(Some("fr"))).unwrap();
    assert_that!(block.contains("review-text-gone")).is_false();
    assert_that!(bullets(&block).iter().any(|l| l.starts_with("- (advisory)") && l.contains("Contexte"))).is_true();
}

#[test]
fn turn_review_does_not_blame_text_the_request_names() {
    let mut s = session();
    s.begin_turn(1, "replace Contexte by New");
    let slide = s.deck().slides[2].id.clone();
    let op = Op::SetParam { target: Target { slide, element: None }, param: "title".into(), value: json!("New") };
    s.apply("Title", vec![op], None).unwrap();
    let block = s.turn_review(&Localizer::new(Some("fr"))).unwrap();
    assert_that!(bullets(&block).iter().any(|l| l.contains("Contexte"))).is_false();
}

#[test]
fn turn_baseline_is_dropped_when_the_turn_ends() {
    let mut s = session();
    changing_turn(&mut s);
    assert_that!(s.turn_baseline.is_some()).is_true();
    s.end_turn();
    assert_that!(s.turn_baseline.is_none()).is_true();
}

#[rstest]
#[case::one_short_sentence("Make the title bold.", false)]
#[case::no_punctuation("retitle", false)]
#[case::a_decimal_number("Set the growth to 3.5 percent", false)]
#[case::two_sentences("Rename X. And add a logo.", true)]
#[case::a_question_then_more("Is it wide? Then shrink it", true)]
#[case::two_lines("rename X\nadd a logo", true)]
#[case::full_width_stops("标题改短。加一个标志", true)]
#[case::blank_lines_only_once("rename X\n\n  ", false)]
#[case::a_final_stop_alone("Rename X.  ", false)]
// Accepted limits of a language-blind test: a compound sentence is one item, an abbreviation two.
#[case::a_compound_sentence_is_missed("Make the title bold and add a logo", false)]
#[case::an_abbreviation_is_counted("Use e.g. a blue theme", true)]
fn several_items_reads_the_request_shape(#[case] request: &str, #[case] expected: bool) {
    assert_that!(several_items(request)).is_equal_to(expected);
}

#[test]
fn several_items_long_request_counts_whatever_its_punctuation() {
    assert_that!(several_items(&"w".repeat(MULTI_ITEM_CHARS))).is_true();
    assert_that!(several_items(&"w".repeat(MULTI_ITEM_CHARS - 1))).is_false();
}

#[test]
fn extras_one_item_request_without_notes_is_not_quoted() {
    let s = session();
    let baseline = TurnBaseline::new("Make the title bold.", s.deck(), &s.registry);
    let extras = baseline.extras(s.deck(), &s.registry, oku_slides_i18n::english());
    assert_that!(extras.notes).is_empty();
    assert_that!(extras.request).is_none();
}

#[test]
fn extras_several_item_request_without_notes_is_quoted() {
    let s = session();
    let baseline = TurnBaseline::new("Make the title bold. Add a logo.", s.deck(), &s.registry);
    let extras = baseline.extras(s.deck(), &s.registry, oku_slides_i18n::english());
    assert_that!(extras.request).is_equal_to(Some("Make the title bold. Add a logo.".to_owned()));
}

#[test]
fn turn_review_of_a_one_item_turn_with_a_text_note_still_carries_the_request() {
    let mut s = session();
    // "retitle" is one item, but the turn removed "Contexte": the gone-text note brings the check.
    changing_turn(&mut s);
    let block = s.turn_review(oku_slides_i18n::english()).unwrap();
    assert_that!(block).contains("Split that request into its items");
}

#[test]
fn turn_review_of_a_one_item_turn_without_notes_keeps_only_the_warnings() {
    let mut s = session();
    s.begin_turn(1, "Add a slide.");
    let op = Op::AddSlide { index: None, defaults: false, slide: Slide::new("neuve", kinds::essentiel::BLANK) };
    s.apply("Slide", vec![op], None).unwrap();
    let block = s.turn_review(oku_slides_i18n::english()).unwrap();
    assert_that!(block).does_not_contain("Add a slide.");
    assert_that!(bullets(&block).iter().any(|l| l.contains("s-libre/e-image"))).is_true();
}
