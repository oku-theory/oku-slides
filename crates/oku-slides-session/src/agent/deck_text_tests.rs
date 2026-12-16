use speculoos::prelude::*;

use super::{Words, holds};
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
fn words_ignore_case_and_accents() {
    let d = deck("Zoë", &[]);
    assert_that!(text(&d).words().contains("zoe")).is_true();
}

#[test]
fn words_match_as_holds_does_line_by_line() {
    let w = Words::new([(1, "The Party starts"), (2, "acme's plan"), (3, "a acme-corp b"), (4, "q3-2026 budget")]);
    assert_that!(w.contains("art")).is_false();
    assert_that!(w.owners("acme").collect::<Vec<_>>()).is_equal_to(vec![2, 3]);
    assert_that!(w.owners("q3-2026").collect::<Vec<_>>()).is_equal_to(vec![4]);
    assert_that!(w.owners("party starts").collect::<Vec<_>>()).is_equal_to(vec![1]);
    assert_that!(w.contains("2026 budget")).is_true();
    assert_that!(w.contains("")).is_false();
}

#[test]
fn slide_words_name_the_slide_and_field_of_each_line() {
    let d = deck("Jane Doe", &[Page("s1", "Plan", "", &[]), Page("s2", "Cloud plan", "", &["Cloud bill"])]);
    let t = text(&d);
    let owners: Vec<(usize, usize)> = t.slide_words().owners("cloud").collect();
    let keys: Vec<(&str, &str)> =
        owners.iter().map(|&(s, f)| (t.slides[s].id.as_str(), t.slides[s].fields[f].key.as_str())).collect();
    assert_that!(keys).is_equal_to(vec![("s2", "s2/title"), ("s2", "s2-body/body")]);
    // The deck's own params are not slides.
    assert_that!(t.slide_words().contains("jane")).is_false();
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
