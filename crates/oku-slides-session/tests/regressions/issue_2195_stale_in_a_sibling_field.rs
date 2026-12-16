//! t-2195: a slide where the turn replaced a wording in one field, but left it in another field of
//! the same kind (two text blocks' bodies), still holds the old wording: the review's stale-text
//! note names it among the slides left behind, beside the slides the turn never touched.

use oku_slides_core::{Op, Target, kinds};
use oku_slides_session::{Judgement, Session};
use serde_json::json;
use speculoos::prelude::*;

use crate::common::{ok, session};

/// A content slide `id` holding one `base/text` block per body, `<id>-<n>` from 1.
fn slide(id: &str, bodies: &[&str]) -> Op {
    let blocks: Vec<_> = bodies
        .iter()
        .enumerate()
        .map(|(n, body)| {
            json!({ "id": format!("{id}-{}", n + 1), "kind": kinds::base::TEXT,
                "params": { "body": [{ "runs": [{ "t": body }] }] } })
        })
        .collect();
    serde_json::from_value(
        json!({ "op": "add_slide", "slide": { "id": id, "kind": kinds::essentiel::CONTENT, "params": { "blocks": blocks } } }),
    )
    .unwrap_or_else(|e| panic!("{e}"))
}

/// The body of block `element` on `slide` set to `text`.
fn body(s: &Session, slide: &str, element: &str, text: &str) -> Op {
    assert_that!(s.deck().slides.iter().any(|x| x.id == slide)).is_true();
    Op::SetParam {
        target: Target { slide: slide.into(), element: Some(element.into()) },
        param: "body".into(),
        value: json!([{ "runs": [{ "t": text }] }]),
    }
}

#[test]
fn issue_2195_a_slide_fixed_in_one_body_but_stale_in_another_is_left_behind() {
    let mut s = session();
    ok(s.new_deck());
    ok(s.apply(
        "slides",
        vec![
            slide("s-a", &["Cloud costs rise every quarter", "Cloud bill doubled this year"]),
            slide("s-b", &["Cloud first strategy for all teams"]),
        ],
        None,
    ));
    s.begin_turn(1, "Rename the costs line");
    let op = body(&s, "s-a", "s-a-1", "Edge costs rise every quarter");
    ok(s.apply("Body", vec![op], None));
    let block = s.turn_review(oku_slides_i18n::english(), &Judgement::Off).unwrap_or_else(|| panic!("no review"));
    let note = block
        .lines()
        .find(|l| l.contains("Cloud") && l.contains("became") && l.contains("Edge"))
        .unwrap_or_else(|| panic!("no stale note in {block}"));
    let (done, left) = note.split_once("still on").unwrap_or_else(|| panic!("{note}"));
    assert_that!(done).contains("(s-a)");
    assert_that!(left).contains("(s-a)");
    assert_that!(left).contains("(s-b)");
}
