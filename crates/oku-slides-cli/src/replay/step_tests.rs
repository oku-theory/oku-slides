use oku_slides_core::{UsageCost, UsageRecord, UsageTab, UsageTokens};
use speculoos::prelude::*;
use time::OffsetDateTime;

use super::*;

fn record(cost: Option<(f64, &str)>, tokens: Option<u64>) -> UsageRecord {
    let mut r = UsageRecord::new(uuid::Uuid::new_v4(), OffsetDateTime::UNIX_EPOCH, UsageTab::Deck, "fake");
    r.cost = cost.map(|(amount, currency)| UsageCost { amount, currency: currency.to_owned() });
    r.tokens = tokens.map(|total| UsageTokens {
        total,
        input: total,
        output: 0,
        thought: None,
        cache_read: None,
        cache_write: None,
    });
    r
}

#[test]
fn usage_totals_sums_every_record() {
    let records = [record(Some((0.25, "USD")), Some(10)), record(Some((0.5, "USD")), Some(5))];
    assert_that!(usage_totals(&records)).is_equal_to((Some(0.75), Some(15)));
}

#[test]
fn usage_totals_one_record_without_usd_makes_the_cost_unknown() {
    let records = [record(Some((0.25, "USD")), Some(10)), record(Some((0.5, "EUR")), None)];
    assert_that!(usage_totals(&records)).is_equal_to((None, None));
}

#[test]
fn usage_totals_no_record_is_unknown_not_zero() {
    assert_that!(usage_totals(&[])).is_equal_to((None, None));
}

#[test]
fn sha256_hex_is_lowercase_hex() {
    assert_that!(sha256_hex(b"abc").as_str())
        .is_equal_to("ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
}

#[test]
fn step_records_leave_out_an_earlier_turn_filed_late() {
    let since = OffsetDateTime::UNIX_EPOCH + time::Duration::hours(1);
    let late = record(Some((0.5, "USD")), None);
    let mut own = record(Some((0.25, "USD")), None);
    own.at = since;
    let mut known = record(Some((1.0, "USD")), None);
    known.at = since + time::Duration::seconds(1);
    let before = BTreeSet::from([known.turn.to_string()]);
    let got = step_records([&late, &own, &known].into_iter(), &before, since);
    assert_that!(got).is_equal_to(vec![own]);
}

fn ran_on(model: Option<&str>) -> UsageRecord {
    let mut r = record(None, None);
    r.model = model.map(str::to_owned);
    r
}

#[test]
fn other_model_every_record_on_the_asked_model_is_none() {
    let records = [ran_on(Some("claude-sonnet-5-5")), ran_on(Some("claude-sonnet-5-5"))];
    assert_that!(other_model(&records, "claude-sonnet-5-5")).is_none();
}

#[test]
fn other_model_names_the_model_the_agent_kept() {
    let records = [ran_on(Some("claude-opus-5-5"))];
    assert_that!(other_model(&records, "sonnet")).is_equal_to(Some(OtherModel::Named("claude-opus-5-5")));
}

#[test]
fn other_model_a_record_without_model_is_not_the_asked_one() {
    let records = [ran_on(Some("m")), ran_on(None)];
    assert_that!(other_model(&records, "m")).is_equal_to(Some(OtherModel::Untold));
}
