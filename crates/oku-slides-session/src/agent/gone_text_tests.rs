use oku_slides_i18n::Localizer;
use speculoos::prelude::*;

use super::{Gone, MAX_TOKENS, gone, line};
use crate::agent::text_fixture::{Page, deck, text};

const LONG: &str = "The plan keeps growing a little more each year";

fn lost(before: &[Page<'_>], after: &[Page<'_>], authors: (&str, &str), request: &str) -> Option<Gone> {
    gone(&text(&deck(authors.0, before)), &text(&deck(authors.1, after)), request)
}

#[test]
fn gone_a_byline_name_removed_is_listed() {
    let page = [Page("s1", LONG, "", &[])];
    let g = lost(&page, &page, ("Jane Doe", ""), "tidy the deck").unwrap();
    assert_that!(g.tokens).is_equal_to(vec!["Jane".to_owned(), "Doe".to_owned()]);
    assert_that!(g.more).is_equal_to(0);
}

#[test]
fn gone_a_name_the_request_spells_is_not_a_loss_whatever_the_case() {
    let page = [Page("s1", LONG, "", &[])];
    assert_that!(lost(&page, &page, ("Jane Doe", ""), "remove JANE DOE from the cover")).is_none();
}

#[test]
fn gone_text_still_anywhere_in_the_deck_is_not_gone() {
    let before = [Page("s1", LONG, "", &["Owner is Jane Doe here today"]), Page("s2", LONG, "", &[])];
    let after = [Page("s1", LONG, "", &[]), Page("s2", LONG, "", &["Owner is JANE DOE here today"])];
    assert_that!(lost(&before, &after, ("x", "x"), "move the owner line")).is_none();
}

#[test]
fn gone_numbers_and_dates_count_but_plain_words_and_sentence_starts_do_not() {
    let before = [Page("s1", LONG, "", &["Revenue grew 12% during 2026 for all of the regions"])];
    let after = [Page("s1", LONG, "", &["Revenue grew during the year for all of the regions"])];
    let g = lost(&before, &after, ("x", "x"), "reword the bullet").unwrap();
    assert_that!(g.tokens).is_equal_to(vec!["12".to_owned(), "2026".to_owned()]);
}

#[test]
fn gone_lowercase_words_and_the_first_word_of_a_sentence_are_not_salient() {
    let before = [Page("s1", LONG, "", &["Clients wait for answers. Markets double every year though"])];
    let after = [Page("s1", LONG, "", &[])];
    // "Clients" opens the line, "Markets" a sentence: neither is a name, and none is a number.
    assert_that!(
        lost(&before, &after, ("x", "x"), "empty the bullet").filter(|g| g.tokens.contains(&"Clients".into()))
    )
    .is_none();
    assert_that!(
        lost(&before, &after, ("x", "x"), "empty the bullet").filter(|g| g.tokens.contains(&"Markets".into()))
    )
    .is_none();
}

#[test]
fn gone_a_name_inside_a_sentence_counts() {
    let before = [Page("s1", LONG, "", &["Contact Camille Durand about the budget today"])];
    let after = [Page("s1", LONG, "", &["Contact the team about the budget today"])];
    let g = lost(&before, &after, ("x", "x"), "reword").unwrap();
    assert_that!(g.tokens).is_equal_to(vec!["Camille".to_owned(), "Durand".to_owned()]);
}

#[test]
fn gone_possessives_and_edge_punctuation_are_stripped() {
    let before = [Page("s1", LONG, "", &["Ask for (Camille's) opinion in the meeting this week"])];
    let after = [Page("s1", LONG, "", &["Ask for an opinion in the meeting this week"])];
    let g = lost(&before, &after, ("x", "x"), "reword").unwrap();
    assert_that!(g.tokens).is_equal_to(vec!["Camille".to_owned()]);
}

#[test]
fn gone_past_the_bound_lists_the_first_and_counts_the_rest() {
    let numbers: Vec<String> = (10..30).map(|n| format!("{n}")).collect();
    let bullet = format!("Figures were {} in all", numbers.join(" "));
    let before = [Page("s1", LONG, "", &[bullet.as_str()])];
    let after = [Page("s1", LONG, "", &[])];
    let g = lost(&before, &after, ("x", "x"), "empty the bullet").unwrap();
    assert_that!(g.tokens).has_length(MAX_TOKENS);
    assert_that!(g.tokens[0].as_str()).is_equal_to("10");
    assert_that!(g.more).is_equal_to(20 - MAX_TOKENS);
}

#[test]
fn gone_an_unchanged_deck_has_none() {
    let page = [Page("s1", LONG, "Kicker Words", &["Contact Camille Durand about 2026 today"])];
    assert_that!(lost(&page, &page, ("Jane Doe", "Jane Doe"), "anything")).is_none();
}

#[test]
fn gone_a_word_inside_another_is_not_a_match() {
    // "Art" is gone, "Party" stays: containment is by whole word.
    let before = [Page("s1", LONG, "", &["Visit the Art show and the Party tonight"])];
    let after = [Page("s1", LONG, "", &["Visit the show and the Party tonight"])];
    let g = lost(&before, &after, ("x", "x"), "reword").unwrap();
    assert_that!(g.tokens).is_equal_to(vec!["Art".to_owned()]);
}

#[test]
fn gone_the_text_of_a_slide_the_turn_removed_is_not_listed() {
    // The turn deleted s1 (or merged it away): what left with it was its decision, not a loss.
    let before = [Page("s1", LONG, "", &["Contact Camille Durand about 2026 today"]), Page("s2", LONG, "", &[])];
    let after = [Page("s2", LONG, "", &[])];
    assert_that!(lost(&before, &after, ("x", "x"), "tidy the deck")).is_none();
}

#[test]
fn gone_a_token_a_kept_slide_lost_too_is_still_listed() {
    let before = [
        Page("s1", LONG, "", &["Contact Camille Durand about the plan"]),
        Page("s2", LONG, "", &["Meet Camille there on the first day"]),
    ];
    let after = [Page("s2", LONG, "", &["Meet the team there on the first day"])];
    let g = lost(&before, &after, ("x", "x"), "tidy the deck").unwrap();
    assert_that!(g.tokens).is_equal_to(vec!["Camille".to_owned()]);
}

#[test]
fn gone_a_sentence_start_with_a_name_shape_counts_on_a_long_line() {
    // An acronym or an inner capital is a name wherever it stands; a plain capital is not.
    let before = [Page("s1", LONG, "", &["SNCF runs the trains. McKinsey wrote the report. Clients wait for it"])];
    let after = [Page("s1", LONG, "", &[])];
    let g = lost(&before, &after, ("x", "x"), "empty the bullet").unwrap();
    assert_that!(g.tokens).is_equal_to(vec!["SNCF".to_owned(), "McKinsey".to_owned()]);
}

#[test]
fn gone_a_long_all_caps_lead_word_is_a_label_not_a_name() {
    // IMPORTANT opens a sentence like a plain word would: its capitals are a style, not a name.
    let before = [Page("s1", LONG, "", &["IMPORTANT check the figures twice before sending the file"])];
    let after = [Page("s1", LONG, "", &[])];
    assert_that!(lost(&before, &after, ("x", "x"), "empty the bullet")).is_none();
}

#[test]
fn gone_an_all_caps_lead_word_needs_lowercase_elsewhere_on_the_line() {
    // A short acronym leads a line of ordinary words: a name. Alone among capitals it says nothing.
    let named = [Page("s1", LONG, "", &["SNCF runs the trains along the coast"])];
    let shouted = [Page("s1", LONG, "", &["SNCF 2026 AND 2027 FIGURES"])];
    let after = [Page("s1", LONG, "", &[])];
    let g = lost(&named, &after, ("x", "x"), "empty the bullet").unwrap();
    assert_that!(g.tokens).is_equal_to(vec!["SNCF".to_owned()]);
    let g = lost(&shouted, &after, ("x", "x"), "empty the bullet").unwrap();
    assert_that!(g.tokens).does_not_contain("SNCF".to_owned());
}

#[test]
fn line_is_localized_and_counts_the_tokens_past_the_list() {
    let g = Gone { tokens: vec!["Jane".into(), "2026".into()], more: 0 };
    let fr = Localizer::new(Some("fr"));
    let (en_line, fr_line) = (line(&g, oku_slides_i18n::english()), line(&g, &fr));
    assert_that!(fr_line.contains("review-text-gone")).is_false();
    assert_that!(fr_line.as_str()).is_not_equal_to(en_line.as_str());
    assert_that!(fr_line).contains("“Jane”, “2026”");
    let more = Gone { tokens: vec!["Jane".into()], more: 7 };
    assert_that!(line(&more, &fr)).contains("7");
    assert_that!(line(&more, &fr).contains("review-text-gone-more")).is_false();
}
