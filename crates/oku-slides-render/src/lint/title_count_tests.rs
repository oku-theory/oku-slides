use rstest::rstest;
use serde_json::{Value, json};
use speculoos::prelude::*;

use super::super::fixture::{deck, no_lists, registry};
use super::super::{Finding, FindingKind, LintThresholds, lint};
use crate::Layout;

fn cards(n: usize) -> Vec<Value> {
    (1..=n).map(|i| json!({ "id": format!("c{i}"), "kind": "base/card", "params": { "title": "x" } })).collect()
}

fn content(title: &Value, blocks: &[Value]) -> Value {
    json!({ "id": "s1", "kind": "essentiel/content", "params": { "title": title, "blocks": blocks } })
}

/// The `(said, shown)` pairs of the title count findings of `slides`, linted in `lang`.
fn counts_of(slides: Value, lang: Option<&str>) -> Vec<(u32, u32)> {
    lint(&deck(slides), &no_lists(), &Layout::default(), &registry(), &LintThresholds::DEFAULT, lang)
        .into_iter()
        .filter_map(|f| match f.kind {
            FindingKind::TitleCount { said, shown } => Some((said, shown)),
            _ => None,
        })
        .collect()
}

/// Title `title` over three cards, in `lang`.
fn over_three(lang: &str, title: &str) -> Vec<(u32, u32)> {
    counts_of(json!([content(&json!(title), &cards(3))]), Some(lang))
}

#[rstest]
// The judge's example, and counts the cards show.
#[case("en", "Five problems, three root causes", vec![(5, 3)])]
#[case("en", "Three root causes", vec![])]
#[case("en", "Four pillars", vec![(4, 3)])]
#[case("en", "4 pillars", vec![(4, 3)])]
#[case("en", "４ pillars", vec![(4, 3)])]
#[case("en", "**Five** problems", vec![(5, 3)])]
// Bounds: 2 and 10 are counts, 1 and 11 are not.
#[case("en", "1 idea", vec![])]
#[case("en", "2 ideas", vec![(2, 3)])]
#[case("en", "10 ideas", vec![(10, 3)])]
#[case("en", "11 ideas", vec![])]
// Years, percentages, money, dates, measures: not counts (each with its positive control).
#[case("en", "Results 2024", vec![])]
#[case("en", "5% growth", vec![])]
#[case("en", "5 % growth", vec![])]
#[case("en", "$5 saved", vec![])]
#[case("en", "5€ saved", vec![])]
#[case("en", "5 years of growth", vec![])]
#[case("en", "5 million users", vec![])]
#[case("en", "Due March 5", vec![])]
#[case("en", "5 march", vec![])]
#[case("en", "5 mistakes", vec![(5, 3)])]
#[case("en", "3.5 stars", vec![])]
#[case("en", "1,000 users", vec![])]
#[case("en", "5 000 users", vec![])]
#[case("en", "3/4 done", vec![])]
#[case("en", "10:30 start", vec![])]
#[case("en", "2024-03 report", vec![])]
#[case("en", "3–5 options", vec![])]
// Letters and hyphens glue: not a count.
#[case("en", "Q3 review", vec![])]
#[case("en", "3D printing", vec![])]
#[case("en", "5G rollout", vec![])]
#[case("en", "2x faster", vec![])]
#[case("en", "3-step plan", vec![])]
#[case("en", "Two-factor login", vec![])]
#[case("en", "Twenty-two ideas", vec![])]
#[case("en", "Often missed", vec![])]
// Labels skip the title whole.
#[case("en", "Step 2 of 4", vec![])]
#[case("en", "Chapter five", vec![])]
// Each value once.
#[case("en", "Five risks, five fixes", vec![(5, 3)])]
// A ranking ("top 5") picks among more items: not a count, but a count next to it still is.
#[case("en", "Top 5 tips", vec![])]
#[case("en", "Top five tips", vec![])]
#[case("en", "The best 5 tips", vec![])]
#[case("en", "Top 5 tips, five steps", vec![(5, 3)])]
#[case("fr", "Top 5 des astuces", vec![])]
#[case("ja", "トップ5の秘訣", vec![])]
#[case("zh-Hans", "前5个问题", vec![])]
// A period ending the title is not an ordinal one.
#[case("en", "Fix these 5.", vec![(5, 3)])]
// French: ordinal, unit, the ambiguous "neuf" left out.
#[case("fr", "Cinq problèmes", vec![(5, 3)])]
#[case("fr", "Trois causes", vec![])]
#[case("fr", "Un regard neuf", vec![])]
#[case("fr", "3. Place", vec![])]
#[case("fr", "5 ans de croissance", vec![])]
#[case("fr", "Étape 2 sur 4", vec![])]
// German, Russian (inflections), Vietnamese (accents matter).
#[case("de", "Fünf Probleme", vec![(5, 3)])]
#[case("de", "5 Jahre Wachstum", vec![])]
#[case("ru", "Пять проблем", vec![(5, 3)])]
#[case("ru", "О четырёх рисках", vec![(4, 3)])]
#[case("ru", "5 лет роста", vec![])]
#[case("vi", "Bốn trụ cột", vec![(4, 3)])]
#[case("vi", "Bon trụ cột", vec![])]
#[case("vi", "Năm 2024", vec![])]
// Scripts without spaces: counters, numerals and labels on the left, measures on the right.
#[case("ja", "五つの課題", vec![(5, 3)])]
#[case("ja", "三つの課題", vec![])]
#[case("ja", "第五項目", vec![])]
#[case("ja", "5つの課題", vec![(5, 3)])]
#[case("ja", "3つの課題", vec![])]
#[case("ja", "５つの課題", vec![(5, 3)])]
#[case("ja", "5年の課題", vec![])]
#[case("zh-Hans", "5个问题", vec![(5, 3)])]
#[case("zh-Hans", "3个问题", vec![])]
#[case("zh-Hans", "2024年计划", vec![])]
// Native digits are read like ASCII ones.
#[case("ar", "٥ مشاكل", vec![(5, 3)])]
#[case("ar", "٣ مشاكل", vec![])]
#[case("hi", "५ समस्याएं", vec![(5, 3)])]
#[case("bn", "৫ সমস্যা", vec![(5, 3)])]
#[case("th", "๕ ข้อ", vec![(5, 3)])]
#[case("zh-Hans", "五个问题", vec![(5, 3)])]
#[case("zh-Hans", "这三个问题", vec![])]
#[case("zh-Hans", "二十个问题", vec![])]
#[case("zh-Hans", "四个月", vec![])]
#[case("zh-Hans", "第四个阶段", vec![])]
#[case("th", "ห้าข้อ", vec![(5, 3)])]
#[case("th", "สามข้อ", vec![])]
#[case("th", "สิบสองข้อ", vec![])]
fn title_count_cases(#[case] lang: &str, #[case] title: &str, #[case] expected: Vec<(u32, u32)>) {
    assert_that!(over_three(lang, title)).named(title).is_equal_to(expected);
}

#[test]
fn title_count_finding_is_on_the_slide() {
    let found = lint(
        &deck(json!([content(&json!("Five problems"), &cards(3))])),
        &no_lists(),
        &Layout::default(),
        &registry(),
        &LintThresholds::DEFAULT,
        Some("en"),
    );
    assert_that!(found).is_equal_to(vec![Finding {
        slide: "s1".into(),
        element: None,
        kind: FindingKind::TitleCount { said: 5, shown: 3 },
    }]);
}

#[test]
fn title_count_matches_any_group_of_the_body() {
    // Two columns of three cards: "Two options" and "Three steps" both hold.
    let column = |id: &str, prefix: &str| {
        let children: Vec<Value> = (1..=3)
            .map(|i| json!({ "id": format!("{prefix}{i}"), "kind": "base/card", "params": { "title": "x" } }))
            .collect();
        json!({ "id": id, "kind": "base/stack", "params": { "children": children } })
    };
    let blocks = vec![column("a", "a"), column("b", "b")];
    for (title, expected) in [("Two options", vec![]), ("Three steps", vec![]), ("Four ideas", vec![(4, 3)])] {
        let got = counts_of(json!([content(&json!(title), &blocks)]), Some("en"));
        assert_that!(got).named(title).is_equal_to(expected);
    }
}

#[test]
fn title_count_groups_same_kinds_list_items_and_rich_lists() {
    let mut blocks = cards(3);
    blocks.push(json!({ "id": "i", "kind": "base/image", "params": {} }));
    assert_that!(counts_of(json!([content(&json!("Four ideas"), &blocks)]), Some("en"))).is_equal_to(vec![(4, 3)]);

    let bullets: Vec<Value> = (0..4).map(|_| json!({ "runs": [{ "t": "x" }], "list": "bullet" })).collect();
    let text = json!({ "id": "t", "kind": "base/text", "params": { "body": bullets } });
    assert_that!(counts_of(json!([content(&json!("Four ideas"), std::slice::from_ref(&text))]), Some("en"))).is_empty();
    assert_that!(counts_of(json!([content(&json!("Five ideas"), std::slice::from_ref(&text))]), Some("en")))
        .is_equal_to(vec![(5, 4)]);
}

#[test]
fn title_count_skips_slides_without_groups_or_with_data() {
    assert_that!(counts_of(json!([content(&json!("Five ideas"), &cards(1))]), Some("en"))).is_empty();
    let mut blocks = cards(3);
    blocks.push(json!({ "id": "ch", "kind": "base/chart", "params": {} }));
    assert_that!(counts_of(json!([content(&json!("Five ideas"), &blocks)]), Some("en"))).is_empty();
    let no_title = json!([{ "id": "s1", "kind": "essentiel/content", "params": { "blocks": cards(3) } }]);
    assert_that!(counts_of(no_title, Some("en"))).is_empty();
    assert_that!(counts_of(json!([content(&json!(""), &cards(3))]), Some("en"))).is_empty();
}

#[test]
fn title_count_reads_rich_titles() {
    let rich = json!([{ "runs": [{ "t": "Five", "bold": true }, { "t": " problems" }] }]);
    assert_that!(counts_of(json!([content(&rich, &cards(3))]), Some("en"))).is_equal_to(vec![(5, 3)]);
}

#[test]
fn title_count_language_is_the_decks_then_the_callers() {
    let with_lang =
        |lang: &str| json!({ "params": { "lang": lang }, "slides": [content(&json!("Cinq problèmes"), &cards(3))] });
    let run = |d: Value, lang: Option<&str>| {
        let d: oku_slides_core::Deck = serde_json::from_value(d).unwrap();
        lint(&d, &no_lists(), &Layout::default(), &registry(), &LintThresholds::DEFAULT, lang).len()
    };
    // The deck's language wins over the caller's, regional tags included.
    assert_that!(run(with_lang("fr"), Some("en"))).is_equal_to(1);
    assert_that!(run(with_lang("fr-CA"), Some("en"))).is_equal_to(1);
    // Without a deck language, the caller's; with none at all, or one not shipped, no check.
    assert_that!(counts_of(json!([content(&json!("Cinq problèmes"), &cards(3))]), Some("fr"))).has_length(1);
    assert_that!(counts_of(json!([content(&json!("Cinq problèmes"), &cards(3))]), Some("en"))).is_empty();
    assert_that!(counts_of(json!([content(&json!("Five problems"), &cards(3))]), None)).is_empty();
    assert_that!(run(with_lang("xx"), Some("en"))).is_equal_to(0);
    assert_that!(counts_of(json!([content(&json!("Five problems"), &cards(3))]), Some("xx"))).is_empty();
}

#[test]
fn title_count_reads_only_the_start_of_a_long_title() {
    let long = format!("{} five problems", "a ".repeat(150));
    assert_that!(over_three("en", &long)).is_empty();
    let thresholds = LintThresholds { max_title_chars: 400, ..LintThresholds::DEFAULT };
    let found = lint(
        &deck(json!([content(&json!(long), &cards(3))])),
        &no_lists(),
        &Layout::default(),
        &registry(),
        &thresholds,
        Some("en"),
    );
    assert_that!(found).has_length(1);
}

/// Slots that hold something are a group: three columns of one card each show three.
#[test]
fn title_count_counts_filled_slots_as_a_group() {
    let card = |id: &str| json!([{ "id": id, "kind": "base/card", "params": { "title": "x" } }]);
    let columns = |title: &str| {
        json!([{ "id": "s1", "kind": "essentiel/columns", "params": {
            "title": title, "a": card("c1"), "b": card("c2"),
            "c": [{ "id": "c3", "kind": "base/card", "params": {} }, { "id": "c4", "kind": "base/card", "params": {} }],
            "empty": [],
        } }])
    };
    assert_that!(counts_of(columns("Three pillars"), Some("en"))).is_empty();
    assert_that!(counts_of(columns("Four pillars"), Some("en"))).is_equal_to(vec![(4, 3)]);
}
