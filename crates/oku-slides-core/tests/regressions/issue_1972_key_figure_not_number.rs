//! t-1972: the replay judge found key-figure widgets holding words ("Domain", "1st", "CI/CD", a
//! lone "0"). A widget now flags its figure (`plain(figure: true)`), and an op that sets such a
//! value to something other than a number is refused with a message naming the value.

use oku_slides_core::*;
use oku_slides_i18n::{Localize, Localizer};
use rstest::rstest;
use serde_json::json;
use speculoos::prelude::*;

use crate::common::kpi_registry;

/// Slide `s` holding a `test-fig/kpi` element `k` at `12 %`.
fn deck() -> Deck {
    let deck = json!({ "slides": [{ "id": "s", "kind": "essentiel/content", "params": { "blocks": [
        { "id": "k", "kind": "test-fig/kpi", "params": { "value": "12 %", "label": "Growth" } }
    ] } }] });
    Deck::from_json(&deck.to_string()).unwrap_or_else(|e| panic!("{e}"))
}

#[rstest]
#[case::word("Domain")]
#[case::ordinal("1st")]
#[case::acronym("CI/CD")]
#[case::lone_zero("0")]
fn issue_1972_word_as_key_figure_is_refused(#[case] value: &str) {
    let mut deck = deck();
    let before = deck.clone();
    let op: Op = serde_json::from_value(
        json!({ "op": "set_param", "target": { "slide": "s", "element": "k" }, "param": "value", "value": value }),
    )
    .unwrap_or_else(|e| panic!("{e}"));
    let err = op.apply(&mut deck, &kpi_registry()).unwrap_err();
    assert_that!(err.kind()).is_equal_to(OpErrorKind::NotAFigure);
    assert_that!(deck).is_equal_to(before);
    let de = err.localize(&Localizer::new(Some("de")));
    assert_that!(de.as_str()).contains(value);
}
