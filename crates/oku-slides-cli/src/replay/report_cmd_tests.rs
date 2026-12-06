use std::path::{Path, PathBuf};

use speculoos::prelude::*;

use oku_slides_i18n::{Localizer, english};
use oku_slides_replay::CompareRow;

use super::{cache_line, relative, route_args};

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
        cache: None,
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

#[test]
fn compare_cache_line_in_french_says_the_share_or_that_it_is_unknown() {
    let fr = Localizer::new(Some("fr"));
    let text = |r: &CompareRow| {
        let (key, args) = cache_line(r);
        fr.tr_with(key, &args)
    };
    let known = CompareRow { cache: Some("42.5".to_owned()), ..row(0, 0, 0) };
    assert_that!(text(&known))
        .is_equal_to("fake-bis+fake : 42.5 % de l’entrée lue depuis le cache du prompt".to_owned());
    assert_that!(cache_line(&row(0, 0, 0)).0).is_equal_to("cli-replay-compare-cache-unknown");
    assert_that!(text(&row(0, 0, 0)))
        .is_equal_to("fake-bis+fake : part lue du cache inconnue (une étape sans compte de cache)".to_owned());
}
