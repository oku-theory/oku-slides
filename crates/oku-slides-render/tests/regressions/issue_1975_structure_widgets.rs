//! The judge kept asking for a timeline, a process, a team or a before/after where the agent
//! had written a lone paragraph or identical cards: base had none of these forms. Base now
//! draws them; each keeps its fields editable, even empty, and its geometry readable.

use oku_slides_core::kinds::base;
use oku_slides_render::{ItemBox, Layout};
use serde_json::{Value, json};
use speculoos::prelude::*;

use crate::common::{box_of, render_with_packs};

/// A content slide whose only block is `kind` with `params`, laid out.
fn render_one(kind: &str, params: &Value) -> Layout {
    render_with_packs(&[], &json!([{ "id": "w", "kind": kind, "params": params }]))
}

/// The item boxes of list `list` of block `w`, in order.
fn items<'a>(layout: &'a Layout, list: &str) -> Vec<&'a ItemBox> {
    layout.items.iter().filter(|i| i.owner == "w" && i.list == list).collect()
}

/// Whether block `w` emits field `name` with a box.
fn has_field(layout: &Layout, name: &str) -> bool {
    layout.fields.iter().any(|f| f.owner == "w" && f.field == name)
}

fn steps() -> Value {
    json!([
        { "id": "a", "date": "2019", "title": "Founded", "detail": "Two people in a garage" },
        { "id": "b", "date": "2021", "title": "First client" },
        { "id": "c", "date": "2024", "title": "Abroad", "detail": "Offices in three countries" },
    ])
}

#[test]
fn timeline_lays_its_steps_left_to_right_with_their_fields() {
    let layout = render_one(base::TIMELINE, &json!({ "steps": steps() }));
    let boxes = items(&layout, "steps");
    let ids: Vec<&str> = boxes.iter().map(|i| i.item.as_str()).collect();
    assert_that!(ids).is_equal_to(vec!["a", "b", "c"]);
    assert_that!(boxes.windows(2).all(|w| w[1].x > w[0].x && (w[1].y - w[0].y).abs() < 0.5)).is_true();
    for field in ["steps/a/date", "steps/a/title", "steps/a/detail", "steps/c/detail"] {
        asserting(field).that(&has_field(&layout, field)).is_true();
    }
}

#[test]
fn timeline_empty_date_or_title_still_emits_an_editable_field() {
    let layout = render_one(base::TIMELINE, &json!({ "steps": [{ "id": "a" }] }));
    for field in ["steps/a/date", "steps/a/title"] {
        asserting(field).that(&has_field(&layout, field)).is_true();
    }
}

#[test]
fn process_panels_share_the_tallest_height() {
    let layout = render_one(
        base::PROCESS,
        &json!({ "steps": [
        { "id": "a", "title": "Discover", "detail": "Interview ten users, map their day, list what slows them down" },
        { "id": "b", "title": "Build" },
    ] }),
    );
    let boxes = items(&layout, "steps");
    assert_that!(boxes.len()).is_equal_to(2);
    assert_that!(boxes[1].x).is_greater_than(boxes[0].x);
    assert_that!((boxes[0].h - boxes[1].h).abs()).is_less_than(0.5);
    assert_that!(has_field(&layout, "steps/b/title")).is_true();
}

#[test]
fn team_puts_leads_above_the_others() {
    let layout = render_one(
        base::TEAM,
        &json!({ "members": [
        { "id": "a", "name": "Bob Durand", "role": "CTO" },
        { "id": "l", "name": "Alice Martin", "role": "CEO", "lead": true },
        { "id": "c", "name": "Chloé Petit", "role": "Design" },
    ] }),
    );
    let boxes = items(&layout, "members");
    let y = |id: &str| boxes.iter().find(|i| i.item == id).map_or_else(|| panic!("no item {id}"), |i| i.y);
    assert_that!(y("l")).is_less_than(y("a"));
    assert_that!((y("a") - y("c")).abs()).is_less_than(0.5);
    assert_that!(has_field(&layout, "members/l/name") && has_field(&layout, "members/c/role")).is_true();
}

#[test]
fn team_without_lead_is_one_row() {
    let layout = render_one(
        base::TEAM,
        &json!({ "members": [
        { "id": "a", "name": "Bob" }, { "id": "b", "name": "Chloé" }, { "id": "c", "name": "Dan" },
    ] }),
    );
    let boxes = items(&layout, "members");
    assert_that!(boxes.len()).is_equal_to(3);
    assert_that!(boxes.windows(2).all(|w| w[1].x > w[0].x && (w[1].y - w[0].y).abs() < 0.5)).is_true();
}

#[test]
fn before_after_sets_the_after_panel_right_of_the_before_one() {
    let layout = render_one(
        base::BEFORE_AFTER,
        &json!({
            "before-label": "Before", "before": [{ "runs": [{ "t": "Quotes by email" }] }],
            "after-label": "After", "after": [{ "runs": [{ "t": "Quotes online" }] }],
        }),
    );
    let field = |name: &str| {
        layout.fields.iter().find(|f| f.owner == "w" && f.field == name).unwrap_or_else(|| panic!("no field {name}"))
    };
    assert_that!(field("after").x).is_greater_than(field("before").x + field("before").w);
    assert_that!(field("after-label").x).is_greater_than(field("before-label").x);
}

#[test]
fn before_after_empty_panels_still_emit_their_fields() {
    let layout = render_one(base::BEFORE_AFTER, &json!({}));
    for field in ["before-label", "before", "after-label", "after"] {
        asserting(field).that(&has_field(&layout, field)).is_true();
    }
}

#[test]
fn before_after_alone_on_a_slide_grows_to_the_body() {
    let layout = render_one(base::BEFORE_AFTER, &json!({ "before": [{ "runs": [{ "t": "A" }] }] }));
    assert_that!(box_of(&layout, "w").h).is_greater_than(200.0);
}

#[rstest::rstest]
#[case::timeline(base::TIMELINE, "steps")]
#[case::process(base::PROCESS, "steps")]
#[case::team(base::TEAM, "members")]
fn structure_widget_with_an_empty_list_keeps_a_height(#[case] kind: &str, #[case] list: &str) {
    let layout = render_one(kind, &json!({ list: [] }));
    assert_that!(box_of(&layout, "w").h).is_greater_than(10.0);
}

#[test]
fn team_name_of_spaces_only_renders_with_its_fields() {
    let layout = render_one(base::TEAM, &json!({ "members": [{ "id": "a", "name": "   ", "role": "CEO" }] }));
    assert_that!(items(&layout, "members").len()).is_equal_to(1);
    assert_that!(has_field(&layout, "members/a/role")).is_true();
}

#[test]
fn timeline_date_that_wraps_stays_above_its_title() {
    let mut steps: Vec<Value> = (0..7).map(|i| json!({ "id": format!("s{i}"), "date": "2024" })).collect();
    steps.push(json!({ "id": "long", "date": "Third quarter of 2026, after the board", "title": "Launch" }));
    let layout = render_one(base::TIMELINE, &json!({ "steps": steps }));
    let field = |name: &str| layout.fields.iter().find(|f| f.owner == "w" && f.field == name).unwrap();
    let (date, title) = (field("steps/long/date"), field("steps/long/title"));
    assert_that!(date.y + date.h).is_less_than_or_equal_to(title.y);
}
