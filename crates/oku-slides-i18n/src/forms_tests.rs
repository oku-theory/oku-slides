use std::collections::BTreeSet;

use speculoos::prelude::*;

use super::own_forms;
use crate::{Localizer, available};

/// Number words left out because they are also common other words (French *neuf* "new",
/// Italian *sei* "you are", Vietnamese *năm* "year", Turkish *on*, Arabic *عشر*).
const AMBIGUOUS: [(&str, u32); 5] = [("fr", 9), ("it", 6), ("vi", 5), ("tr", 10), ("ar", 10)];

fn numbers(locale: &str) -> Vec<(u32, Vec<String>)> {
    (2..=10).map(|n| (n, own_forms(locale, &format!("lint-count-{n}")))).collect()
}

#[test]
fn own_forms_every_locale_defines_every_count_key() {
    for locale in available() {
        let own = Localizer::build(locale, None);
        for key in (2..=10).map(|n| format!("lint-count-{n}")).chain([
            "lint-count-measures".into(),
            "lint-count-labels".into(),
            "lint-count-ranks".into(),
        ]) {
            assert_that!(own.has(&key)).named(&format!("{locale} {key}")).is_true();
        }
        for (n, forms) in numbers(locale) {
            let expected_empty = AMBIGUOUS.contains(&(locale, n));
            assert_that!(forms.is_empty()).named(&format!("{locale} lint-count-{n}")).is_equal_to(expected_empty);
        }
        assert_that!(own_forms(locale, "lint-count-measures")).named(locale).is_not_empty();
        assert_that!(own_forms(locale, "lint-count-labels")).named(locale).is_not_empty();
        assert_that!(own_forms(locale, "lint-count-ranks")).named(locale).is_not_empty();
    }
}

#[test]
fn own_forms_number_words_name_one_number_and_no_measure_or_label() {
    for locale in available() {
        // A label may also be a measure ("day 3", "3 days"): only number words must be unique.
        let words: BTreeSet<String> =
            ["lint-count-measures", "lint-count-labels"].iter().flat_map(|k| own_forms(locale, k)).collect();
        let mut numbers_seen = BTreeSet::new();
        for (n, forms) in numbers(locale) {
            for form in forms {
                let clash = words.contains(&form) || !numbers_seen.insert(form.clone());
                assert_that!(clash).named(&format!("{locale} lint-count-{n} {form}")).is_false();
            }
        }
    }
}

#[test]
fn own_forms_are_lowercased_trimmed_and_never_english() {
    assert_that!(own_forms("en", "lint-count-3")).is_equal_to(vec!["three".to_owned()]);
    assert_that!(own_forms("fr", "lint-count-3")).is_equal_to(vec!["trois".to_owned()]);
    assert_that!(own_forms("fr-CA", "lint-count-3")).is_equal_to(vec!["trois".to_owned()]);
    assert_that!(own_forms("ru", "lint-count-3")).contains("трёх".to_owned());
    assert_that!(own_forms("ja", "lint-count-3")).contains("三つ".to_owned());
    assert_that!(own_forms("de", "lint-count-measures")).contains("jahre".to_owned());
    // An ambiguous word left out stays out: never borrowed from English.
    assert_that!(own_forms("fr", "lint-count-9")).is_empty();
}

#[test]
fn own_forms_unknown_locale_or_key_gives_none() {
    assert_that!(own_forms("xx", "lint-count-3")).is_empty();
    assert_that!(own_forms("fr", "lint-count-11")).is_empty();
}
