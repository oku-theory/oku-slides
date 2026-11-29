//! Tag names, ids and the JSON form of a tag.

use std::collections::BTreeSet;

use oku_slides_i18n::{Localize, Localizer};
use rstest::rstest;
use speculoos::prelude::*;
use time::macros::datetime;

use super::*;
use crate::OpErrorKind;

#[rstest]
#[case::trimmed("  Rapport  ", "Rapport")]
#[case::longest(&"é".repeat(MAX_TAG_NAME_CHARS), &"é".repeat(MAX_TAG_NAME_CHARS))]
fn check_tag_name_valid_returns_trimmed(#[case] name: &str, #[case] expected: &str) {
    assert_that!(check_tag_name(name).map_err(|e| e.kind())).is_equal_to(Ok(expected.to_owned()));
}

#[rstest]
#[case::empty("")]
#[case::blank("   ")]
#[case::too_long(&"a".repeat(MAX_TAG_NAME_CHARS + 1))]
#[case::control("a\u{7}")]
fn check_tag_name_invalid_is_refused(#[case] name: &str) {
    let err = check_tag_name(name).map(|_| ()).map_err(|e| e.kind());
    assert_that!(err).is_equal_to(Err(OpErrorKind::TagName));
}

#[test]
fn check_tag_name_refusal_is_localized_fr() {
    let Err(err) = check_tag_name("") else { panic!("an empty name is refused") };
    let fr = Localizer::new(Some("fr"));
    assert_that!(err.localize(&fr)).is_equal_to(fr.tr("op-tag-name"));
}

#[test]
fn tag_id_invalid_is_refused() {
    assert_that!(TagId::try_from("a b".to_owned()).is_err()).is_true();
    assert_that!(TagId::try_from("v1_ok".to_owned()).map(String::from).ok()).is_equal_to(Some("v1_ok".to_owned()));
}

#[test]
fn tag_json_round_trips_with_hex_frontier_and_utc_date() {
    let json = r#"{"name":"v1","date":"2026-11-28T12:00:00+02:00","frontier":"0a0b"}"#;
    let tag: Tag = serde_json::from_str(json).unwrap_or_else(|e| panic!("{e}"));
    assert_that!(tag.date).is_equal_to(datetime!(2026-11-28 10:00 UTC));
    assert_that!(tag.frontier.as_bytes()).is_equal_to(&[0x0a, 0x0b][..]);
    assert_that!(tag.bases).is_equal_to(BTreeSet::new());
    let back = serde_json::to_value(&tag).unwrap_or_else(|e| panic!("{e}"));
    assert_that!(back)
        .is_equal_to(serde_json::json!({"name": "v1", "date": "2026-11-28T10:00:00Z", "frontier": "0a0b"}));
}

#[test]
fn tag_json_frontier_over_limit_is_refused() {
    let frontier = "00".repeat(MAX_TAG_FRONTIER_BYTES + 1);
    let json = format!(r#"{{"name":"v1","date":"2026-11-28T10:00:00Z","frontier":"{frontier}"}}"#);
    assert_that!(serde_json::from_str::<Tag>(&json).is_err()).is_true();
}

#[test]
fn tag_name_key_ignores_case() {
    assert_that!(tag_name_key("Rapport")).is_equal_to(tag_name_key("RAPPORT"));
}

#[rstest]
#[case::untrimmed(" x")]
#[case::control("a\\u0007")]
#[case::empty("")]
#[case::too_long(&"a".repeat(MAX_TAG_NAME_CHARS + 1))]
fn tag_json_invalid_name_is_refused(#[case] name: &str) {
    let json = format!(r#"{{"name":"{name}","date":"2026-11-28T10:00:00Z","frontier":"0a0b"}}"#);
    assert_that!(serde_json::from_str::<Tag>(&json).is_err()).is_true();
}

#[rstest]
#[case::before_year_0("0000-01-01T00:30:00+01:00")]
#[case::after_year_9999("9999-12-31T23:30:00-01:00")]
fn tag_json_date_out_of_range_in_utc_is_refused(#[case] date: &str) {
    let json = format!(r#"{{"name":"v1","date":"{date}","frontier":"0a0b"}}"#);
    assert_that!(serde_json::from_str::<Tag>(&json).is_err()).is_true();
}

#[test]
fn tags_pinning_names_only_the_tags_holding_one_of_the_bases() {
    let base =
        |c: char| BaseId::try_from(format!("sha256:{}", c.to_string().repeat(64))).unwrap_or_else(|e| panic!("{e}"));
    let tag = |name: &str, bases: &[char]| Tag {
        name: name.to_owned(),
        date: datetime!(2026-11-28 10:00 UTC),
        frontier: TagFrontier::new(vec![1]).unwrap_or_else(|| panic!("frontier")),
        bases: bases.iter().map(|c| base(*c)).collect(),
    };
    let mut deck =
        Deck::from_json(r#"{"slides":[{"id":"s","kind":"essentiel/content"}]}"#).unwrap_or_else(|e| panic!("{e}"));
    for (id, t) in [("t1", tag("T1", &['a'])), ("t2", tag("T2", &['b'])), ("t3", tag("T3", &['a', 'c']))] {
        deck.tags.insert(TagId::try_from(id.to_owned()).unwrap_or_else(|e| panic!("{e}")), t);
    }

    let names = deck.tags_pinning(&BTreeSet::from([base('a')]));

    assert_that!(names).is_equal_to(vec!["T1", "T3"]);
}
