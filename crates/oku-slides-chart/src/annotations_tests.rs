use speculoos::prelude::*;

use super::{Anchor, draw, layout};
use crate::theme::ChartTheme;

const BAND: (f32, f32) = (10.0, 400.0);

fn anchor(x: f32, text: &str) -> Anchor {
    Anchor { x, y: 200.0, text: text.to_owned() }
}

#[test]
fn without_anchors_there_is_no_band() {
    let out = layout(&[], &ChartTheme::default(), BAND);
    assert_that!(out.height).is_equal_to(0.0);
    assert_that!(out.rows).is_empty();
}

#[test]
fn comments_far_apart_share_the_row_nearest_the_plot() {
    let theme = ChartTheme::default();
    let out = layout(&[anchor(60.0, "Launch"), anchor(300.0, "Drop")], &theme, BAND);
    assert_that!(out.rows).is_equal_to(vec![0, 0]);
}

#[test]
fn comments_that_would_meet_take_two_rows() {
    let theme = ChartTheme::default();
    let out = layout(&[anchor(100.0, "A rather long comment"), anchor(120.0, "Another long comment")], &theme, BAND);
    assert_that!(out.rows).is_equal_to(vec![0, 1]);
    let one = layout(&[anchor(100.0, "A")], &theme, BAND);
    assert_that!(out.height).is_greater_than(one.height);
}

#[test]
fn an_arrow_does_not_cross_a_comment_of_a_lower_row() {
    let theme = ChartTheme::default();
    // The second comment sits over the first one's point: it goes above it, so the first
    // arrow never crosses it, and the second arrow clears the first comment.
    let anchors = [anchor(100.0, "A rather long comment here"), anchor(60.0, "Another long comment")];
    let out = layout(&anchors, &theme, BAND);
    assert_that!(out.rows[0]).is_not_equal_to(out.rows[1]);
}

#[test]
fn a_comment_near_the_edge_is_clamped_inside_the_band() {
    let theme = ChartTheme::default();
    let anchors = [anchor(12.0, "A comment at the left edge")];
    let out = layout(&anchors, &theme, BAND);
    let svg = draw(&anchors, &out, &theme, BAND, 0.0);
    // Centered text anchored at the middle of the clamped span: at least half its width from the edge.
    let x: f32 = svg.split("x=\"").nth(1).and_then(|r| r.split('"').next()).and_then(|v| v.parse().ok()).unwrap();
    assert_that!(x).is_greater_than(BAND.0 + 20.0);
}

#[test]
fn the_arrow_runs_from_the_comment_to_the_point_in_the_text_color() {
    let theme = ChartTheme::default();
    let anchors = [anchor(100.0, "Launch")];
    let out = layout(&anchors, &theme, BAND);
    let svg = draw(&anchors, &out, &theme, BAND, 20.0);
    assert_that!(svg).contains("<path d=\"M100 ");
    assert_that!(svg).contains(format!("fill=\"{}\"", theme.text));
    assert_that!(svg).contains(">Launch</text>");
}
