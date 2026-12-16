//! t-2038: "Top 5 tips" over three items warned (a ranking picks among more items than it
//! shows), digit counts glued to a counter (`5つ`, `5个`) were not read, and digits of other
//! scripts (Arabic-Indic, Devanagari) were not read either.

use oku_slides_core::{Deck, ResolvedLists};
use oku_slides_render::{FindingKind, Layout, LintThresholds, lint};
use rstest::rstest;
use serde_json::json;
use speculoos::prelude::*;

use crate::common::frozen_registry;

/// The `(said, shown)` counts announced by `title` over three cards, in `lang`.
fn said(lang: &str, title: &str) -> Vec<(u32, u32)> {
    let cards: Vec<_> =
        (1..=3).map(|i| json!({ "id": format!("c{i}"), "kind": "base/card", "params": { "title": "x" } })).collect();
    let slide = json!({ "id": "s1", "kind": "essentiel/content", "params": { "title": title, "blocks": cards } });
    let deck = Deck::from_json(&json!({ "slides": [slide] }).to_string()).unwrap_or_else(|e| panic!("{e}"));
    lint(&deck, &ResolvedLists::new(), &Layout::default(), &frozen_registry(), &LintThresholds::DEFAULT, Some(lang))
        .into_iter()
        .filter_map(|f| match f.kind {
            FindingKind::TitleCount { said, shown } => Some((said, shown)),
            _ => None,
        })
        .collect()
}

#[rstest]
#[case("en", "Top 5 tips", vec![])]
#[case("en", "Five tips", vec![(5, 3)])]
#[case("fr", "Top 5 des astuces", vec![])]
#[case("ja", "5つの課題", vec![(5, 3)])]
#[case("zh-Hans", "5个问题", vec![(5, 3)])]
#[case("ar", "٥ مشاكل", vec![(5, 3)])]
#[case("hi", "५ समस्याएं", vec![(5, 3)])]
// A counter followed by more of a word is not a count: "5個人" is five individuals' amount of
// people, "4大学" three... universities (大 is a counter of "三大").
#[case("ja", "5個人の意見", vec![])]
#[case("ja", "4大学の挑戦", vec![])]
#[case("zh-Hans", "4大学的故事", vec![])]
#[case("zh-Hans", "5个人的故事", vec![])]
#[case("th", "5ข้อ", vec![(5, 3)])]
#[case("ja", "5つA", vec![])]
// An unspaced-script word right before the digits is not glue; the counter still makes a count.
#[case("ja", "課題は5つ", vec![(5, 3)])]
#[case("zh-Hans", "我们有5个问题", vec![(5, 3)])]
#[case("zh-Hans", "这5个问题", vec![(5, 3)])]
#[case("ja", "A5つ", vec![])]
// Rankings glued to their digits are none, counter or not.
#[case("ja", "トップ5", vec![])]
#[case("zh-Hans", "前5", vec![])]
#[case("ja", "トップ5つ", vec![])]
#[case("zh-Hans", "前5个问题", vec![])]
#[case("zh-Hans", "5个3.5倍", vec![])]
fn a_ranking_is_no_count_and_native_digits_are_counts(
    #[case] lang: &str,
    #[case] title: &str,
    #[case] expected: Vec<(u32, u32)>,
) {
    assert_that!(said(lang, title)).named(title).is_equal_to(expected);
}
