//! Short content sat in the top third of a content slide, its lower half empty:
//! cards in columns kept their own height, a lone paragraph or a key figure with
//! two bullets stayed under the title. Columns and card grids now stretch to the
//! body height, short content is balanced vertically (`body.align`, `middle` by
//! default), the title keeps its `title.gap` above the body, and a full slide
//! still fits its body.

use std::collections::BTreeMap;

use oku_slides_core::kinds::{base, essentiel};
use oku_slides_render::{Layout, ZoneBox};
use serde_json::{Value, json};
use speculoos::prelude::*;

use crate::common::{box_of, renderer, theme_tokens};

const LOREM: &str = "Teams ship weekly, measure adoption per feature and retire what nobody uses within a quarter.";

fn para(t: &str, list: Option<&str>) -> Value {
    match list {
        Some(l) => json!({ "list": l, "runs": [{ "t": t }] }),
        None => json!({ "runs": [{ "t": t }] }),
    }
}

fn text(id: &str, body: &[Value]) -> Value {
    json!({ "id": id, "kind": base::TEXT, "params": { "body": body } })
}

fn card(id: &str, body: &[Value]) -> Value {
    json!({ "id": id, "kind": base::CARD, "params": { "title": format!("Card {id}"), "body": body } })
}

fn render_with(params: &Value, align: Option<&str>) -> Layout {
    let deck = json!({ "slides": [{ "id": "s", "kind": essentiel::CONTENT, "params": params }] });
    let deck = crate::common::deck_with_data(deck);
    let mut r = renderer();
    if let Some(a) = align {
        let mut tokens = theme_tokens(None);
        tokens["component"]["essentiel"]["body"]["align"] = Value::from(a);
        r.set_theme(Some(tokens)).unwrap_or_else(|e| panic!("{e}"));
    }
    r.render(&deck, &BTreeMap::new()).unwrap_or_else(|e| panic!("{e}")).layout().clone()
}

fn render(params: &Value) -> Layout {
    render_with(params, None)
}

fn zone(l: &Layout) -> &ZoneBox {
    l.zones.first().unwrap_or_else(|| panic!("no body zone"))
}

/// Bottom of the body: `page.height - page.margin-bottom`, in pt.
fn body_bottom(l: &Layout) -> f64 {
    let page = &l.tokens.as_ref().unwrap_or_else(|| panic!("no tokens"))["page"];
    let v = |k: &str| page[k].as_f64().unwrap_or_else(|| panic!("page.{k} missing"));
    v("height") - v("margin-bottom")
}

fn space(l: &Layout, name: &str) -> f64 {
    let t = l.tokens.as_ref().unwrap_or_else(|| panic!("no tokens"));
    t["space"][name].as_f64().unwrap_or_else(|| panic!("space.{name} missing"))
}

#[test]
fn cards_in_columns_stretch_to_the_body_bottom() {
    let l = render(&json!({ "title": "Three levers", "layout": "columns",
        "blocks": [card("a", &[para("One.", None)]), card("b", &[para("Two.", None)]),
            card("c", &[para("Three.", None)])] }));
    let bottom = body_bottom(&l);
    for id in ["a", "b", "c"] {
        let b = box_of(&l, id);
        asserting(&format!("card {id} ends at {} for a body ending at {bottom}", b.y + b.h))
            .that(&(b.y + b.h))
            .is_close_to(bottom, 1.0);
    }
}

#[test]
fn card_grid_in_a_stack_stretches_to_the_body_bottom() {
    let grid = json!({ "id": "g", "kind": base::STACK, "params": { "layout": "grid", "count": 2, "children": [
        card("a", &[para("One.", None)]), card("b", &[para("Two.", None)]),
        card("c", &[para("Three.", None)]), card("d", &[para("Four.", None)])] } });
    let l = render(&json!({ "title": "Four principles", "blocks": [text("i", &[para("Intro.", None)]), grid] }));
    let bottom = body_bottom(&l);
    let (a, d) = (box_of(&l, "a"), box_of(&l, "d"));
    asserting(&format!("last card ends at {} for a body ending at {bottom}", d.y + d.h))
        .that(&(d.y + d.h))
        .is_close_to(bottom, 1.0);
    // Both rows share the height: a card is far taller than its two lines.
    assert_that!(a.h).is_greater_than(200.0);
}

#[test]
fn lone_paragraph_is_balanced_vertically_in_the_body() {
    let l = render(&json!({ "title": "One sentence", "blocks": [text("t", &[para("We grow by doing less.", None)])] }));
    let (z, t) = (zone(&l), box_of(&l, "t"));
    let (zone_mid, text_mid) = (z.y + z.h / 2.0, t.y + t.h / 2.0);
    asserting(&format!("text centered at {text_mid}, body at {zone_mid}")).that(&text_mid).is_close_to(zone_mid, 2.0);
}

#[test]
fn top_body_align_keeps_short_content_under_the_title() {
    let l = render_with(
        &json!({ "title": "One sentence", "blocks": [text("t", &[para("We grow by doing less.", None)])] }),
        Some("top"),
    );
    let (z, t) = (zone(&l), box_of(&l, "t"));
    asserting(&format!("text at {}, body top at {}", t.y, z.y)).that(&t.y).is_close_to(z.y, 2.0);
}

#[test]
fn key_figure_keeps_the_title_gap_above_it() {
    let figure = json!({ "id": "k", "kind": base::TEXT, "style": { "size": "display" },
        "params": { "body": [para("+42 %", None)] } });
    let l = render(&json!({ "title": "Revenue grew", "kicker": "Results",
        "blocks": [figure, text("b", &[para("Enterprise tier.", Some("bullet")), para("Flat churn.", Some("bullet"))])] }));
    let title = l.fields.iter().find(|f| f.owner == "s" && f.field == "title").unwrap_or_else(|| panic!("no title"));
    let k = box_of(&l, "k");
    let gap = space(&l, "lg");
    asserting(&format!("figure at {}, title ends at {}", k.y, title.y + title.h))
        .that(&(k.y - (title.y + title.h)))
        .is_greater_than_or_equal_to(gap - 0.5);
}

#[test]
fn full_bullet_slide_does_not_overflow() {
    let bullets: Vec<Value> = (1..=8).map(|n| para(&format!("Point {n}: {LOREM}"), Some("bullet"))).collect();
    let l = render(&json!({ "title": "Everything we heard", "kicker": "Findings", "blocks": [text("d", &bullets)] }));
    let (d, bottom) = (box_of(&l, "d"), body_bottom(&l));
    asserting(&format!("text ends at {}, body at {bottom}", d.y + d.h))
        .that(&(d.y + d.h))
        .is_less_than_or_equal_to(bottom + 0.5);
}

#[test]
fn full_card_columns_do_not_overflow() {
    let body = || [para(LOREM, None), para(LOREM, Some("bullet")), para(LOREM, Some("bullet"))];
    let l = render(&json!({ "title": "Three workstreams", "layout": "columns",
        "blocks": [card("a", &body()), card("b", &body()), card("c", &body())] }));
    let bottom = body_bottom(&l);
    for id in ["a", "b", "c"] {
        let b = box_of(&l, id);
        asserting(&format!("card {id} ends at {}, body at {bottom}", b.y + b.h))
            .that(&(b.y + b.h))
            .is_less_than_or_equal_to(bottom + 0.5);
        // The card is not cut: its text ends inside it.
        let f = l.fields.iter().find(|f| f.owner == id && f.field == "body").unwrap_or_else(|| panic!("no body"));
        asserting(&format!("card {id} text ends at {}, card at {}", f.y + f.h, b.y + b.h))
            .that(&(f.y + f.h))
            .is_less_than_or_equal_to(b.y + b.h);
    }
}

#[test]
fn free_element_stays_at_its_frame_whatever_the_body_align() {
    let params = || {
        json!({ "title": "Free layout", "elements": [{ "id": "f", "kind": base::TEXT,
            "frame": { "x": 0, "y": 0, "w": 600, "h": 300 }, "params": { "body": [para("Left free text", None)] } }] })
    };
    let (l, l_top) = (render(&params()), render_with(&params(), Some("top")));
    let (middle, top) = (box_of(&l, "f"), box_of(&l_top, "f"));
    asserting(&format!("free text at {} in middle, {} in top", middle.y, top.y))
        .that(&middle.y)
        .is_close_to(top.y, 0.5);
    let f = l.fields.iter().find(|f| f.owner == "f" && f.field == "body").unwrap_or_else(|| panic!("no body"));
    asserting(&format!("text at {}, frame at {}", f.y, middle.y)).that(&f.y).is_close_to(middle.y, 2.0);
}
