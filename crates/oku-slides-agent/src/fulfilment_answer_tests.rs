use rstest::rstest;
use speculoos::prelude::*;

use oku_slides_session::{FulfilmentInput, Judgement, Missing};

use super::{FULFILMENT_ITEMS, fulfilment_prompt, parse_answer};

fn item(n: usize) -> String {
    format!(r#"{{"item":"item {n}","where":"{n}","why":"absent"}}"#)
}

#[test]
fn prompt_holds_only_the_tagged_request_and_outline() {
    let input = FulfilmentInput { request: "add a footer".into(), outline: "1. Intro".into(), deck_stamp: 4 };
    assert_that!(fulfilment_prompt(&input).as_str()).is_equal_to(
        "<oku-slides-request>add a footer</oku-slides-request>\n<oku-slides-outline>1. Intro</oku-slides-outline>",
    );
}

#[test]
fn parse_empty_list_is_nothing() {
    assert_that!(parse_answer(r#" {"missing":[]} "#).ok()).is_equal_to(Some(Judgement::Nothing));
}

#[test]
fn parse_items_maps_where_to_place() {
    let judged = parse_answer(r#"{"missing":[{"item":"footer","where":"2, 3","why":"no footer"}]}"#).ok();
    let missing = Missing { item: "footer".into(), place: "2, 3".into(), why: "no footer".into() };
    assert_that!(judged).is_equal_to(Some(Judgement::Found(vec![missing])));
}

#[test]
fn parse_accepts_one_fenced_block() {
    let text = "Here it is:\n```json\n{\"missing\":[]}\n```\n";
    assert_that!(parse_answer(text).ok()).is_equal_to(Some(Judgement::Nothing));
}

#[rstest]
#[case::prose("Everything is there.")]
#[case::bare_array(r#"[{"item":"a","where":"1","why":"b"}]"#)]
#[case::unknown_key(r#"{"missing":[],"note":"ok"}"#)]
#[case::missing_why(r#"{"missing":[{"item":"a","where":"1"}]}"#)]
#[case::two_fenced_blocks("```\n{\"missing\":[]}\n```\n```\n{\"missing\":[]}\n```")]
fn parse_refuses(#[case] text: &str) {
    assert_that!(parse_answer(text)).is_err();
}

#[test]
fn parse_keeps_the_first_fulfilment_items_items() {
    let items: Vec<String> = (1..=FULFILMENT_ITEMS + 2).map(item).collect();
    let text = format!(r#"{{"missing":[{}]}}"#, items.join(","));
    let Ok(Judgement::Found(found)) = parse_answer(&text) else { panic!("not found: {text}") };
    assert_that!(found).has_length(FULFILMENT_ITEMS);
    assert_that!(found[0].item.as_str()).is_equal_to("item 1");
    assert_that!(found[FULFILMENT_ITEMS - 1].item.as_str()).is_equal_to(format!("item {FULFILMENT_ITEMS}").as_str());
}

#[test]
fn bad_answer_display_and_debug_hold_no_model_text() {
    let secret = "SECRET-CANARY";
    let text = format!(r#"{{"missing":[],"{secret}":"{secret}"}}"#);
    let Err(e) = parse_answer(&text) else { panic!("parsed") };
    assert_that!(e.to_string().contains(secret)).is_false();
    assert_that!(format!("{e:?}").contains(secret)).is_false();
}
