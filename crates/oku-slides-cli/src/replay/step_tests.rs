use oku_slides_core::{
    FulfilmentFailure, FulfilmentOutcome, FulfilmentUsage, UsageCost, UsageRecord, UsageRoute, UsageTab, UsageTokens,
};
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

fn cached(input: u64, read: Option<u64>, write: Option<u64>) -> UsageRecord {
    let mut r = record(None, Some(input));
    r.tokens = r.tokens.map(|t| UsageTokens { cache_read: read, cache_write: write, ..t });
    r
}

#[test]
fn usage_cache_sums_every_record() {
    let records = [cached(10, Some(20), Some(5)), cached(1, Some(2), Some(0))];
    assert_that!(usage_cache(&records)).is_equal_to(Some(CacheTokens { input: 11, read: 22, write: 5 }));
}

#[test]
fn usage_cache_one_record_without_cache_write_is_unknown() {
    let records = [cached(10, Some(20), Some(5)), cached(1, Some(2), None)];
    assert_that!(usage_cache(&records)).is_none();
    assert_that!(usage_cache(&[cached(10, None, Some(1))])).is_none();
}

#[test]
fn usage_cache_record_without_tokens_or_no_record_is_unknown_not_zero() {
    assert_that!(usage_cache(&[record(Some((0.1, "USD")), None)])).is_none();
    assert_that!(usage_cache(&[])).is_none();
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

fn routed(model: Option<&str>, role: &str) -> UsageRecord {
    let mut r = ran_on(model);
    r.route = Some(UsageRoute { role: role.to_owned(), reason: "decided:0.9".to_owned() });
    r
}

fn pair() -> AgentSpec {
    AgentSpec::parse("claude:claude-haiku-4-5+claude:claude-sonnet-5-5").unwrap_or_else(|e| panic!("{e}"))
}

#[test]
fn other_model_every_record_on_the_asked_model_is_none() {
    let agent = AgentSpec::parse("fake:claude-sonnet-5-5").unwrap_or_else(|e| panic!("{e}"));
    let records = [ran_on(Some("claude-sonnet-5-5")), ran_on(Some("claude-sonnet-5-5"))];
    assert_that!(other_model(&records, &agent)).is_none();
}

#[test]
fn other_model_names_the_model_the_agent_kept() {
    let agent = AgentSpec::parse("fake:sonnet").unwrap_or_else(|e| panic!("{e}"));
    let records = [ran_on(Some("claude-opus-5-5"))];
    let other = OtherModel { asked: "sonnet".to_owned(), used: Some("claude-opus-5-5".to_owned()) };
    assert_that!(other_model(&records, &agent)).is_equal_to(Some(other));
}

#[test]
fn other_model_a_record_without_model_is_not_the_asked_one() {
    let agent = AgentSpec::parse("fake:m").unwrap_or_else(|e| panic!("{e}"));
    let records = [ran_on(Some("m")), ran_on(None)];
    let other = OtherModel { asked: "m".to_owned(), used: None };
    assert_that!(other_model(&records, &agent)).is_equal_to(Some(other));
}

#[test]
fn other_model_accepts_the_model_of_the_target_that_ran() {
    let agent = pair();
    let records = [routed(Some("claude-haiku-4-5"), "simple"), routed(Some("claude-sonnet-5-5"), "complex")];
    assert_that!(other_model(&records, &agent)).is_none();
    // The model of the other side is a mismatch.
    let swapped = [routed(Some("claude-sonnet-5-5"), "simple")];
    let other = OtherModel { asked: "claude-haiku-4-5".to_owned(), used: Some("claude-sonnet-5-5".to_owned()) };
    assert_that!(other_model(&swapped, &agent)).is_equal_to(Some(other));
    // A record without a route went to the complex side.
    assert_that!(other_model(&[ran_on(Some("claude-sonnet-5-5"))], &agent)).is_none();
}

#[test]
fn other_model_a_target_without_a_model_accepts_any() {
    let agent = AgentSpec::parse("fake+fake:m").unwrap_or_else(|e| panic!("{e}"));
    assert_that!(other_model(&[routed(Some("whatever"), "simple")], &agent)).is_none();
    assert_that!(other_model(&[routed(None, "complex")], &agent)).is_some();
}

#[test]
fn ran_takes_the_routed_record() {
    let mut first = ran_on(Some("claude-sonnet-5-5"));
    first.agent = "claude".to_owned();
    let second = routed(Some("claude-haiku-4-5"), "simple");
    let got = ran(&[first, second.clone()]);
    assert_that!(got.route).is_equal_to(second.route);
    assert_that!(got.agent).is_equal_to(Some("fake".to_owned()));
    assert_that!(got.model).is_equal_to(Some("claude-haiku-4-5".to_owned()));
}

#[test]
fn ran_without_a_route_keeps_the_first_agent_and_model() {
    let got = ran(&[ran_on(Some("m"))]);
    assert_that!(got).is_equal_to(Ran { route: None, agent: Some("fake".to_owned()), model: Some("m".to_owned()) });
    assert_that!(ran(&[])).is_equal_to(Ran::default());
}

fn judged(cost: Option<(f64, &str)>, outcome: FulfilmentOutcome) -> UsageRecord {
    let mut r = record(Some((9.0, "USD")), Some(5));
    r.fulfilment = Some(FulfilmentUsage {
        agent: "fake".into(),
        model: None,
        tokens: None,
        cost: cost.map(|(amount, currency)| UsageCost { amount, currency: currency.to_owned() }),
        outcome,
    });
    r
}

#[test]
fn step_reads_the_fulfilment_sub_records() {
    let records = [
        record(Some((1.0, "USD")), Some(10)),
        judged(Some((0.25, "USD")), FulfilmentOutcome::Found(2)),
        judged(Some((0.5, "USD")), FulfilmentOutcome::Failed(FulfilmentFailure::Timeout)),
    ];
    let got = fulfilment_step(&records);
    assert_that!(got).is_equal_to(Some(FulfilmentStep {
        cost_usd: Some(0.75),
        outcomes: vec![FulfilmentOutcome::Found(2), FulfilmentOutcome::Failed(FulfilmentFailure::Timeout)],
    }));
    // A record's own cost stays the agent's: the judge's is counted apart, never added to it.
    assert_that!(usage_totals(&records).0).is_equal_to(Some(19.0));
}

#[test]
fn step_with_a_given_up_judge_has_a_zero_cost() {
    let given_up = FulfilmentOutcome::Failed(FulfilmentFailure::GivenUp);
    let got = fulfilment_step(&[judged(Some((0.0, "USD")), given_up.clone())]);
    assert_that!(got).is_equal_to(Some(FulfilmentStep { cost_usd: Some(0.0), outcomes: vec![given_up] }));
}

#[test]
fn step_with_an_unknown_judge_cost_keeps_none() {
    for bad in [None, Some((0.5, "EUR"))] {
        let records =
            [judged(Some((0.25, "USD")), FulfilmentOutcome::Nothing), judged(bad, FulfilmentOutcome::Nothing)];
        let got = fulfilment_step(&records).unwrap_or_else(|| panic!("no step"));
        assert_that!(got.cost_usd).is_none();
        assert_that!(got.outcomes.len()).is_equal_to(2);
    }
}

#[test]
fn step_without_fulfilment_keeps_none() {
    assert_that!(fulfilment_step(&[record(Some((1.0, "USD")), None)])).is_none();
    assert_that!(fulfilment_step(&[])).is_none();
}
