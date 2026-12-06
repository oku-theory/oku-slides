use speculoos::prelude::*;

use super::*;

fn facts() -> TurnFacts {
    TurnFacts {
        text: "Slide 5, the total is 450.".to_owned(),
        attachments: 0,
        slides: Some(32),
        first: false,
        tune: false,
        deck: true,
    }
}

#[test]
fn hard_rule_plain_turn_is_none() {
    assert_that!(hard_rule(&facts())).is_none();
}

#[test]
fn hard_rule_first_turn_is_first() {
    assert_that!(hard_rule(&TurnFacts { first: true, ..facts() })).is_equal_to(Some(HardRule::First));
}

#[test]
fn hard_rule_non_deck_wins_over_first() {
    let all = TurnFacts { first: true, tune: true, attachments: 2, deck: false, ..facts() };
    assert_that!(hard_rule(&all)).is_equal_to(Some(HardRule::NotDeck));
}

#[test]
fn hard_rule_first_wins_over_tune() {
    assert_that!(hard_rule(&TurnFacts { first: true, tune: true, ..facts() })).is_equal_to(Some(HardRule::First));
}

#[test]
fn hard_rule_tune_wins_over_attachment() {
    assert_that!(hard_rule(&TurnFacts { tune: true, attachments: 1, ..facts() })).is_equal_to(Some(HardRule::Tune));
}

#[test]
fn hard_rule_any_attachment_is_attachment() {
    assert_that!(hard_rule(&TurnFacts { attachments: 1, ..facts() })).is_equal_to(Some(HardRule::Attachment));
}

#[test]
fn hard_rule_attachment_wins_over_long() {
    let text = "a".repeat(LONG_CHARS + 1);
    assert_that!(hard_rule(&TurnFacts { text, attachments: 1, ..facts() })).is_equal_to(Some(HardRule::Attachment));
}

#[test]
fn hard_rule_1500_chars_is_none_1501_is_long() {
    // "é" is two bytes: the cap counts characters.
    let at_cap = TurnFacts { text: "é".repeat(LONG_CHARS), ..facts() };
    let over = TurnFacts { text: "é".repeat(LONG_CHARS + 1), ..facts() };
    assert_that!(hard_rule(&at_cap)).is_none();
    assert_that!(hard_rule(&over)).is_equal_to(Some(HardRule::Long));
}

#[test]
fn prompt_ends_with_the_turn_text() {
    let p = prompt("Route.\n", &facts());
    assert_that!(p.as_str()).is_equal_to("Route.\nTurn (slides: 32, attachments: 0): Slide 5, the total is 450.");
}

#[test]
fn prompt_unknown_slide_count_is_a_question_mark() {
    let p = prompt("", &TurnFacts { slides: None, attachments: 1, ..facts() });
    assert_that!(p.as_str()).starts_with("Turn (slides: ?, attachments: 1): ");
}
