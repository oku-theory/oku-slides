use std::path::{Path, PathBuf};

use speculoos::prelude::*;

use oku_slides_i18n::{Localizer, english};
use oku_slides_replay::CompareRow;

use super::{relative, route_args};

#[test]
fn relative_goes_up_then_down() {
    assert_that!(relative(Path::new("/r/runs"), Path::new("/r/runs/t1/fake"))).is_equal_to(PathBuf::from("t1/fake"));
    assert_that!(relative(Path::new("/r/runs/a"), Path::new("/r/runs/b/fake"))).is_equal_to(PathBuf::from("../b/fake"));
    assert_that!(relative(Path::new("/x/y"), Path::new("/z/w"))).is_equal_to(PathBuf::from("../../z/w"));
    assert_that!(relative(Path::new("/r"), Path::new("/r"))).is_equal_to(PathBuf::new());
}

fn row(simple: usize, routed: usize, fallbacks: usize) -> CompareRow {
    CompareRow {
        agent: "fake-bis+fake".to_owned(),
        headline: "-".to_owned(),
        delta: "-".to_owned(),
        steps: "-".to_owned(),
        cost: "0.0000".to_owned(),
        unknown_turns: 0,
        flagged: 0,
        simple,
        routed,
        fallbacks,
    }
}

#[test]
fn compare_routes_line_says_simple_out_of_routed_and_the_fallbacks_in_plural() {
    let line = |l: &Localizer, r: &CompareRow| l.tr_with("cli-replay-compare-routes", &route_args(r));
    assert_that!(line(english(), &row(2, 5, 1))).is_equal_to("fake-bis+fake: simple 2/5, 1 fallback".to_owned());
    assert_that!(line(english(), &row(2, 5, 3))).is_equal_to("fake-bis+fake: simple 2/5, 3 fallbacks".to_owned());
    let fr = Localizer::new(Some("fr"));
    assert_that!(line(&fr, &row(0, 4, 0))).is_equal_to("fake-bis+fake : simple 0/4, 0 repli".to_owned());
}
