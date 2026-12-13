//! t-2012, t-2011, t-2009: the slide lint is computed only when its findings are asked for, a
//! write's reply leaves out what the change did not make, and splits blocking errors from
//! advisories.

use oku_slides_core::{Op, Target};
use serde_json::json;
use speculoos::prelude::*;

use crate::common::{fixture_path, session};

fn title(slide: &str, text: &str) -> Op {
    Op::SetParam { target: Target { slide: slide.into(), element: None }, param: "title".into(), value: json!(text) }
}

#[test]
fn a_plain_render_does_not_lint_until_the_findings_are_asked_for() {
    let mut s = session();
    s.open(&fixture_path()).unwrap_or_else(|e| panic!("{e:?}"));
    s.apply("t", vec![title("s-ch1", "Plain")], None).unwrap_or_else(|e| panic!("{e:?}"));
    s.svg("s-ch1").unwrap_or_else(|e| panic!("{e:?}"));
    assert_that!(s.lint().is_none()).is_true();
    assert_that!(s.linted().unwrap_or_else(|e| panic!("{e:?}")).is_some()).is_true();
}

#[test]
fn a_write_reply_repeats_a_blocking_error_the_touched_slide_already_had() {
    let mut s = session();
    s.open(&fixture_path()).unwrap_or_else(|e| panic!("{e:?}"));
    s.apply("t", vec![title("s-ch1", "[Chapter name]")], None).unwrap_or_else(|e| panic!("{e:?}"));
    let l = oku_slides_i18n::english();
    // An edit of the same slide that leaves the placeholder where it was: a blocking error on a
    // slide the write touched is told again (only advisories are filtered to the fresh ones).
    let other = Op::SetParam {
        target: Target { slide: "s-ch1".into(), element: None },
        param: "subtitle".into(),
        value: json!("Sub"),
    };
    let ((), check) = s.checked(l, |s| s.apply("t", vec![other], None)).unwrap_or_else(|e| panic!("{e:?}"));
    assert_that!(check.errors.iter().any(|e| e.contains("[Chapter name]"))).is_true();
}

#[test]
fn a_placeholder_is_a_blocking_error_not_a_warning() {
    let mut s = session();
    s.open(&fixture_path()).unwrap_or_else(|e| panic!("{e:?}"));
    let l = oku_slides_i18n::english();
    let ((), check) = s
        .checked(l, |s| s.apply("t", vec![title("s-ch1", "[Chapter name]")], None))
        .unwrap_or_else(|e| panic!("{e:?}"));
    assert_that!(check.errors.iter().any(|e| e.contains("[Chapter name]"))).is_true();
    assert_that!(check.warnings.iter().any(|e| e.contains("[Chapter name]"))).is_false();
}
