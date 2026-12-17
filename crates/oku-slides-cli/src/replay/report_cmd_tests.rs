use std::path::{Path, PathBuf};

use speculoos::prelude::*;

use oku_slides_i18n::{FluentValue, Localizer, english};
use oku_slides_replay::{CompareRow, FulfilmentRow};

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
        fulfilment: None,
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

#[test]
fn compare_fulfilment_line_says_cost_share_and_outcomes_in_english_and_french() {
    let mut r = row(0, 0, 0);
    r.fulfilment = Some(FulfilmentRow {
        cost: "0.2500".to_owned(),
        unknown: 1,
        share: "20.0".to_owned(),
        found: 2,
        nothing: 1,
        failed: "1 (timeout 1)".to_owned(),
        other: 1,
    });
    let Some(f) = r.fulfilment.as_ref() else { panic!("no row") };
    let args: Vec<(&str, FluentValue<'static>)> = f.args(&r.agent).into_iter().map(|(k, v)| (k, v.into())).collect();
    let line = |l: &Localizer| l.tr_with("replay-report-fulfilment", &args);
    let en = line(english());
    assert_that!(en.as_str()).contains("cost 0.2500 USD (20.0 % of agent and judge cost, 1 of unknown cost)");
    assert_that!(en.as_str()).contains("failed 1 (timeout 1), unrecognized 1");
    let fr = line(&Localizer::new(Some("fr")));
    assert_that!(fr.as_str()).contains("juge de complétude, coût 0.2500 USD (20.0 % du coût de l’agent et du juge");
    assert_that!(fr.as_str()).contains("non reconnu 1");
}
