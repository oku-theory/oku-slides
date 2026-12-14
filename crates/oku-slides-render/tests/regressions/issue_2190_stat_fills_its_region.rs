//! Two key figures on a dark slide came out white, at the display size in a mostly empty body,
//! their label, change and context packed together (t-2190). In a region of fixed height the
//! values now grow to fill it (within their column and a cap) and the lines under the value keep a
//! gap, widened in t-2232 (`lg` under the value, `md` between the lines). Their colors on a painted slide are checked with the other widgets' (`issue_2043`).

use oku_slides_core::kinds::base;
use oku_slides_render::{FieldBox, Layout};
use serde_json::{Value, json};
use speculoos::prelude::*;

use crate::common::{box_of, render_with_packs, space_token, token_size};

/// Two figures as the agent wrote them for a share and a quarter's sales.
fn two_figures() -> Value {
    json!([
        { "id": "a", "value": "38", "unit": "%", "label": "des ventes annuelles", "context": "575 k€ sur 1 530 k€" },
        { "id": "b", "value": "170", "unit": "k€", "label": "de ventes au T4", "delta": "+42 %",
          "context": "contre 120 k€ au T1" }
    ])
}

/// Field `name` of block `w`.
fn field<'a>(layout: &'a Layout, name: &str) -> &'a FieldBox {
    layout.fields.iter().find(|f| f.owner == "w" && f.field == name).unwrap_or_else(|| panic!("no field {name}"))
}

fn size_of(layout: &Layout, name: &str) -> f64 {
    field(layout, name).style.as_ref().map_or(0.0, |s| s.size)
}

#[test]
fn values_alone_on_a_slide_grow_past_the_display_size_and_fit_their_column() {
    let layout =
        render_with_packs(&[], &json!([{ "id": "w", "kind": base::STAT, "params": { "figures": two_figures() } }]));
    let display = token_size("display");
    let size = size_of(&layout, "figures/a/value");
    asserting(&format!("value at {size}")).that(&size).is_greater_than(1.5 * display);
    asserting("capped").that(&size).is_less_than_or_equal_to(2.0 * display + 0.01);
    // Both values share one size, and each value with its unit stays inside its column.
    assert_that!((size_of(&layout, "figures/b/value") - size).abs()).is_less_than(0.01);
    let frame = box_of(&layout, "w");
    let column = (frame.w - space_token("lg")) / 2.0;
    for id in ["a", "b"] {
        let (value, unit) =
            (field(&layout, &format!("figures/{id}/value")), field(&layout, &format!("figures/{id}/unit")));
        asserting(id).that(&(unit.x + unit.w - value.x)).is_less_than(column);
    }
}

#[test]
fn a_long_value_grows_only_as_far_as_its_column() {
    let figures = json!([{ "id": "a", "value": "1 234 567 890", "unit": "€", "label": "Revenue" },
        { "id": "b", "value": "2", "label": "Sites" }]);
    let layout = render_with_packs(&[], &json!([{ "id": "w", "kind": base::STAT, "params": { "figures": figures } }]));
    let frame = box_of(&layout, "w");
    let column = (frame.w - space_token("lg")) / 2.0;
    let (value, unit) = (field(&layout, "figures/a/value"), field(&layout, "figures/a/unit"));
    assert_that!(unit.x + unit.w - value.x).is_less_than_or_equal_to(column + 0.5);
    // It still grew, and the short figure took the same size, not the cap.
    let size = size_of(&layout, "figures/a/value");
    asserting(&format!("value at {size}")).that(&size).is_greater_than(token_size("display") + 0.01);
    assert_that!((size_of(&layout, "figures/b/value") - size).abs()).is_less_than(0.01);
    assert_that!(size).is_less_than(2.0 * token_size("display") - 0.01);
}

#[test]
fn a_short_region_bounds_the_figure_to_its_share_of_the_height() {
    // A long text above leaves the stat a short region: its height, not the width, bounds the value.
    let line = |i: usize| json!({ "runs": [{ "t": format!("Line {i} of a long introduction to the figure.") }] });
    let body: Vec<Value> = (0..10).map(line).collect();
    let text = json!({ "id": "t", "kind": base::TEXT, "params": { "body": body } });
    let figures = json!([{ "id": "a", "value": "2", "label": "Sites", "context": "Since 2024" }]);
    let stat = json!({ "id": "w", "kind": base::STAT, "params": { "figures": figures } });
    let layout = render_with_packs(&[], &json!([text, stat]));
    let size = size_of(&layout, "figures/a/value");
    asserting(&format!("value at {size} in {}", box_of(&layout, "w").h))
        .that(&size)
        .is_less_than(2.0 * token_size("display") - 0.01);
    assert_that!(size).is_greater_than(token_size("display") + 0.01);
    let region = box_of(&layout, "w");
    let (value, context) = (field(&layout, "figures/a/value"), field(&layout, "figures/a/context"));
    let figure = context.y + context.h - value.y;
    asserting(&format!("figure {figure} at {size} in {}", region.h))
        .that(&figure)
        .is_less_than_or_equal_to(0.6 * region.h + 1.0);
}

#[test]
fn a_stat_in_a_stack_keeps_the_display_size() {
    // A stack lays its children out at their own height: the stat sees no region to fill.
    let stat = json!({ "id": "w", "kind": base::STAT, "params": { "figures": two_figures() } });
    let stack = json!({ "id": "st", "kind": base::STACK, "params": { "layout": "rows", "children": [stat] } });
    let layout = render_with_packs(&[], &json!([stack]));
    assert_that!((size_of(&layout, "figures/a/value") - token_size("display")).abs()).is_less_than(0.01);
}

#[test]
fn the_value_and_the_lines_under_it_keep_a_gap() {
    let layout =
        render_with_packs(&[], &json!([{ "id": "w", "kind": base::STAT, "params": { "figures": two_figures() } }]));
    let lines = ["label", "delta", "context"].map(|n| field(&layout, &format!("figures/b/{n}")));
    for pair in lines.windows(2) {
        let gap = pair[1].y - (pair[0].y + pair[0].h);
        asserting(&format!("{} to {}: {gap}", pair[0].field, pair[1].field))
            .that(&gap)
            .is_greater_than_or_equal_to(space_token("md") - 0.5);
    }
    // The value stands apart from its label (t-2232).
    let (value, label) = (field(&layout, "figures/b/value"), field(&layout, "figures/b/label"));
    let under = label.y - (value.y + value.h);
    asserting(&format!("value to label: {under}")).that(&under).is_greater_than_or_equal_to(space_token("lg") - 0.5);
}
