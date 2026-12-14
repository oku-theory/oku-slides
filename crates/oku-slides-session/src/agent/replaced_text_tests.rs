use oku_slides_i18n::Localizer;
use speculoos::prelude::*;

use super::{MAX_NOTES, MAX_SLIDES, Stale, line, stale};
use crate::agent::text_fixture::{Page, deck, text};

fn run(before: &[Page<'_>], after: &[Page<'_>]) -> (Vec<Stale>, usize) {
    stale(&text(&deck("x", before)), &text(&deck("x", after)))
}

fn numbers(places: &[(usize, String)]) -> Vec<usize> {
    places.iter().map(|(n, _)| *n).collect()
}

#[test]
fn stale_a_title_term_replaced_on_the_cover_only_lists_the_others() {
    let before = [
        Page("s1", "Cloud migration plan", "", &[]),
        Page("s2", "Cloud costs this year", "", &[]),
        Page("s3", "Staffing", "", &[]),
        Page("s4", "Cloud risks", "", &[]),
    ];
    let after = [
        Page("s1", "Edge migration plan", "", &[]),
        Page("s2", "Cloud costs this year", "", &[]),
        Page("s3", "Staffing", "", &[]),
        Page("s4", "Cloud risks", "", &[]),
    ];
    let (found, more) = run(&before, &after);
    assert_that!(more).is_equal_to(0);
    assert_that!(found).has_length(1);
    assert_that!(found[0].old.as_str()).is_equal_to("Cloud");
    assert_that!(found[0].new.as_str()).is_equal_to("Edge");
    assert_that!(numbers(&found[0].done)).is_equal_to(vec![1]);
    assert_that!(numbers(&found[0].left)).is_equal_to(vec![2, 4]);
}

#[test]
fn stale_a_replacement_that_reached_every_slide_lists_nothing() {
    let before = [Page("s1", "Cloud plan", "", &[]), Page("s2", "Cloud costs", "", &[])];
    let after = [Page("s1", "Edge plan", "", &[]), Page("s2", "Edge costs", "", &[])];
    assert_that!(run(&before, &after)).is_equal_to((Vec::new(), 0));
}

#[test]
fn stale_the_old_wording_in_another_kind_of_field_is_left_alone() {
    // The title changed; the other slide holds the word in a bullet, not in a title.
    let before = [Page("s1", "Cloud plan", "", &[]), Page("s2", "Costs", "", &["The cloud bill doubled"])];
    let after = [Page("s1", "Edge plan", "", &[]), Page("s2", "Costs", "", &["The cloud bill doubled"])];
    assert_that!(run(&before, &after).0).is_empty();
}

#[test]
fn stale_text_the_turn_added_is_not_blamed() {
    // s2 did not hold the old wording before the turn: the agent wrote it there.
    let before = [Page("s1", "Cloud plan", "", &[]), Page("s2", "Costs", "", &[])];
    let after = [Page("s1", "Edge plan", "", &[]), Page("s2", "Cloud costs", "", &[])];
    assert_that!(run(&before, &after).0).is_empty();
}

#[test]
fn stale_insertions_deletions_and_extensions_are_not_replacements() {
    let before = [Page("s1", "Cloud plan", "", &[]), Page("s2", "Cloud costs", "", &[])];
    // Deletion, then insertion, then an extension of the same word (`Cloud` kept inside `Cloudy`).
    for changed in ["plan", "Cloud big plan", "Cloudy plan"] {
        let after = [Page("s1", changed, "", &[]), Page("s2", "Cloud costs", "", &[])];
        assert_that!(run(&before, &after).0).is_empty();
    }
}

#[test]
fn stale_a_case_only_change_is_not_a_replacement() {
    let before = [Page("s1", "Roadmap plan", "", &[]), Page("s2", "Roadmap costs", "", &[])];
    let after = [Page("s1", "roadmap plan", "", &[]), Page("s2", "Roadmap costs", "", &[])];
    assert_that!(run(&before, &after).0).is_empty();
}

#[test]
fn stale_a_whole_sentence_rewrite_is_not_a_term_replacement() {
    let long_old = "one two three four five six seven eight";
    let before = [Page("s1", long_old, "", &[]), Page("s2", long_old, "", &[])];
    let after = [Page("s1", "completely different", "", &[]), Page("s2", long_old, "", &[])];
    assert_that!(run(&before, &after).0).is_empty();
}

#[test]
fn stale_a_short_common_word_is_not_a_term() {
    let before = [Page("s1", "Plan the work", "", &[]), Page("s2", "Plan the budget", "", &[])];
    let after = [Page("s1", "Plan our work", "", &[]), Page("s2", "Plan the budget", "", &[])];
    assert_that!(run(&before, &after).0).is_empty();
}

#[test]
fn stale_a_year_or_a_name_is_a_term_even_when_short() {
    let before = [Page("s1", "Budget 2026", "", &[]), Page("s2", "Review 2026", "", &[])];
    let after = [Page("s1", "Budget 2027", "", &[]), Page("s2", "Review 2026", "", &[])];
    let (found, _) = run(&before, &after);
    assert_that!(found).has_length(1);
    assert_that!(found[0].old.as_str()).is_equal_to("2026");
    let before = [Page("s1", "Ask Kim", "", &[]), Page("s2", "Ask Kim again", "", &[])];
    let after = [Page("s1", "Ask Lee", "", &[]), Page("s2", "Ask Kim again", "", &[])];
    let (found, _) = run(&before, &after);
    assert_that!(numbers(&found[0].left)).is_equal_to(vec![2]);
}

#[test]
fn stale_the_old_wording_as_part_of_another_word_does_not_count() {
    let before = [Page("s1", "Cloud plan", "", &[]), Page("s2", "Cloudy outlook", "", &[])];
    let after = [Page("s1", "Edge plan", "", &[]), Page("s2", "Cloudy outlook", "", &[])];
    assert_that!(run(&before, &after).0).is_empty();
}

#[test]
fn stale_a_bullet_phrase_replaced_in_one_list_is_found_in_the_others() {
    let before = [
        Page("s1", "A", "", &["Reduce churn rate sharply", "Hire a lead"]),
        Page("s2", "B", "", &["Reduce churn rate sharply"]),
    ];
    let after = [
        Page("s1", "A", "", &["Lower attrition sharply", "Hire a lead"]),
        Page("s2", "B", "", &["Reduce churn rate sharply"]),
    ];
    let (found, _) = run(&before, &after);
    assert_that!(found).has_length(1);
    assert_that!(found[0].old.as_str()).is_equal_to("Reduce churn rate");
    assert_that!(numbers(&found[0].left)).is_equal_to(vec![2]);
}

#[test]
fn stale_a_changed_paragraph_count_is_not_a_replacement() {
    let before = [Page("s1", "A", "", &["Reduce churn", "Other"]), Page("s2", "B", "", &["Reduce churn"])];
    let after = [Page("s1", "A", "", &["Lower attrition"]), Page("s2", "B", "", &["Reduce churn"])];
    assert_that!(run(&before, &after).0).is_empty();
}

#[test]
fn stale_unchanged_decks_and_deck_params_alone_list_nothing() {
    let pages = [Page("s1", "Cloud plan", "", &[]), Page("s2", "Cloud costs", "", &[])];
    assert_that!(run(&pages, &pages).0).is_empty();
    // The author changed: a deck param, not a slide field.
    let (b, a) = (text(&deck("Jane Doe", &pages)), text(&deck("John Roe", &pages)));
    assert_that!(stale(&b, &a).0).is_empty();
}

fn pages<'a>(ids: &'a [String], twins: &'a [String], old: &'a [String], titles: &'a [String]) -> Vec<Page<'a>> {
    let own = ids.iter().zip(titles).map(|(id, t)| Page(id, t, "", &[]));
    let kept = twins.iter().zip(old).map(|(id, t)| Page(id, t, "", &[]));
    own.chain(kept).collect()
}

#[test]
fn stale_past_the_bound_lists_the_first_and_counts_the_rest() {
    let terms = ["alpha-one", "bravo-two", "charlie-three", "delta-four", "echo-five", "foxtrot-six"];
    let old: Vec<String> = terms.iter().map(|t| format!("About {t}")).collect();
    let new: Vec<String> = (0..terms.len()).map(|i| format!("About fresh{i}")).collect();
    let ids: Vec<String> = (0..terms.len()).map(|i| format!("c{i}")).collect();
    let twins: Vec<String> = (0..terms.len()).map(|i| format!("d{i}")).collect();
    // Each term is replaced on its own slide and still held by a twin slide.
    let (found, more) = run(&pages(&ids, &twins, &old, &old), &pages(&ids, &twins, &old, &new));
    assert_that!(found).has_length(MAX_NOTES);
    assert_that!(more).is_equal_to(terms.len() - MAX_NOTES);
}

#[test]
fn line_is_localized_names_both_sides_and_counts_slides_past_the_list() {
    let many: Vec<_> = (1..=MAX_SLIDES + 3).map(|n| (n + 1, format!("s{n}"))).collect();
    let s = Stale { old: "Cloud".into(), new: "Edge".into(), done: vec![(1, "s0".into())], left: many };
    let fr = Localizer::new(Some("fr"));
    let text = line(&s, &fr);
    assert_that!(text.contains("review-text-stale")).is_false();
    assert_that!(text.contains("review-list-more")).is_false();
    assert_that!(text).contains("Cloud");
    assert_that!(text).contains("diapositive 1 (s0)");
    assert_that!(text).contains("3");
    assert_that!(text.as_str()).is_not_equal_to(line(&s, oku_slides_i18n::english()).as_str());
}
