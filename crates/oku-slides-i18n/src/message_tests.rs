use speculoos::prelude::*;

use super::*;

#[test]
fn message_with_args_localizes_and_displays_in_english() {
    let m = Message::new("chart-series-empty").arg("index", 2usize);
    assert_that!(m.localize(&Localizer::new(Some("fr")))).is_equal_to("série 2 sans données".to_owned());
    assert_that!(m.to_string()).is_equal_to("series 2 has no data".to_owned());
}

#[test]
fn message_number_reads_a_number_parameter_only() {
    let m = Message::new("data-row-cut").arg("count", 3usize).arg("name", "ventes");
    assert_that!(m.number("count")).is_equal_to(Some(3.0));
    assert_that!(m.number("name")).is_none();
    assert_that!(m.number("absent")).is_none();
}

#[test]
fn message_text_reads_a_text_parameter_only() {
    let reason = Message::new("chart-series-empty").arg("index", 2usize);
    let m = Message::new("data-row-cut").arg("count", 3usize).arg("name", "ventes").arg("why", reason);
    assert_that!(m.text("name")).is_equal_to(Some("ventes"));
    assert_that!(m.text("count")).is_none();
    assert_that!(m.text("why")).is_none();
    assert_that!(m.text("absent")).is_none();
}

#[test]
fn message_nested_as_arg_localizes_in_the_same_locale() {
    let reason = Message::new("chart-series-empty").arg("index", 2usize);
    let m = Message::new("data-row-cut").arg("count", 3usize).arg("name", reason.clone());
    let fr = Localizer::new(Some("fr"));
    let expected = fr.tr_with("data-row-cut", &[("count", 3usize.into()), ("name", reason.localize(&fr).into())]);
    assert_that!(m.localize(&fr)).is_equal_to(expected);
    assert_that!(m.number("name")).is_none();
}
