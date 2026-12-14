//! Key figures and ratios were only numbers: no trend behind a figure, no way to show a value in a
//! range. A `base/stat` figure takes a `trend` text of numbers drawn as a sparkline under its value
//! (a drawing, edited in the inspector, not a text field), and `base/gauge` draws values as a ring
//! or a half ring.

use oku_slides_core::kinds::base;
use oku_slides_render::{FieldBox, ItemBox, Layout};
use serde_json::{Value, json};
use speculoos::prelude::*;

use crate::common::render_with_packs;

/// A content slide whose only block is `kind` with `params`, laid out.
fn render(kind: &str, params: &Value) -> Layout {
    render_with_packs(&[], &json!([{ "id": "w", "kind": kind, "params": params }]))
}

/// The item boxes of list `list` of block `w`.
fn items<'a>(layout: &'a Layout, list: &str) -> Vec<&'a ItemBox> {
    layout.items.iter().filter(|i| i.owner == "w" && i.list == list).collect()
}

/// Field `name` of block `w`, if it is emitted.
fn field<'a>(layout: &'a Layout, name: &str) -> Option<&'a FieldBox> {
    layout.fields.iter().find(|f| f.owner == "w" && f.field == name)
}

#[test]
fn a_trend_leaves_the_figure_text_fields_in_place() {
    let plain = render(base::STAT, &json!({ "figures": [{ "id": "a", "value": "92", "label": "Score" }] }));
    let trended = render(
        base::STAT,
        &json!({ "figures": [{ "id": "a", "value": "92", "label": "Score", "trend": "84 86 85 89 92" }] }),
    );
    for layout in [&plain, &trended] {
        for name in ["figures/a/value", "figures/a/label"] {
            asserting(name).that(&field(layout, name).is_some()).is_true();
        }
    }
    assert_that!(items(&trended, "figures").len()).is_equal_to(1);
}

#[test]
fn a_one_number_trend_does_not_fail_the_render() {
    let layout = render(base::STAT, &json!({ "figures": [{ "id": "a", "value": "92", "trend": "7" }] }));
    assert_that!(items(&layout, "figures").len()).is_equal_to(1);
}

#[test]
fn gauges_sit_left_to_right_each_with_its_fields() {
    let layout = render(
        base::GAUGE,
        &json!({ "gauges": [
            { "id": "a", "value": 72, "unit": "%", "label": "Adoption" },
            { "id": "b", "value": 94, "label": "Uptime" },
        ] }),
    );
    let boxes = items(&layout, "gauges");
    let ids: Vec<&str> = boxes.iter().map(|i| i.item.as_str()).collect();
    assert_that!(ids).is_equal_to(vec!["a", "b"]);
    assert_that!(boxes[1].x > boxes[0].x + boxes[0].w - 0.5).is_true();
    for name in ["gauges/a/label", "gauges/a/unit", "gauges/b/label"] {
        asserting(name).that(&field(&layout, name).is_some()).is_true();
    }
}

#[test]
fn a_half_ring_and_an_out_of_range_value_render() {
    let layout = render(
        base::GAUGE,
        &json!({ "form": "half", "gauges": [{ "id": "a", "value": 250, "min": 0, "max": 100, "label": "Over" }] }),
    );
    assert_that!(items(&layout, "gauges").len()).is_equal_to(1);
}
