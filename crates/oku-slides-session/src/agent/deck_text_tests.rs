use speculoos::prelude::*;

use super::holds;
use crate::agent::text_fixture::{Page, deck, text};

#[test]
fn text_reads_deck_params_then_each_slide_field_by_key() {
    let d = deck("Jane Doe", &[Page("s1", "Plan", "Intro", &["First", "Second"])]);
    let t = text(&d);
    let deck_keys: Vec<_> = t.deck.iter().map(|f| f.key.as_str()).collect();
    assert_that!(deck_keys).is_equal_to(vec!["deck/title", "deck/author"]);
    let slide = &t.slides[0];
    assert_that!(slide.id.as_str()).is_equal_to("s1");
    let body = slide.fields.iter().find(|f| f.key == "s1-body/body").unwrap();
    assert_that!(body.lines.clone()).is_equal_to(vec!["First".to_owned(), "Second".to_owned()]);
    assert_that!(body.class.as_str()).is_equal_to("body");
    assert_that!(slide.fields.iter().any(|f| f.key == "s1/title" && f.class == "title")).is_true();
}

#[test]
fn folded_ignores_case_and_accents() {
    let d = deck("Zoë", &[]);
    assert_that!(text(&d).folded()).contains("zoe");
}

#[test]
fn holds_matches_whole_words_only() {
    assert_that!(holds("the party", "art")).is_false();
    assert_that!(holds("the art show", "art")).is_true();
    assert_that!(holds("acme's plan", "acme")).is_true();
    assert_that!(holds("a acme-corp b", "acme")).is_true();
    assert_that!(holds("x", "")).is_false();
}

#[test]
fn holds_a_number_inside_other_digits_is_not_a_match() {
    assert_that!(holds("budget 2026", "202")).is_false();
    assert_that!(holds("budget 2026.", "2026")).is_true();
}
