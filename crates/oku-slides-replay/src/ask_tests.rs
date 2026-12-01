use std::path::Path;

use serde_json::{Value, json};
use speculoos::prelude::*;

use super::*;
use crate::ReplayErrorKind;

fn option(id: &str, label: &str) -> AskOption {
    AskOption { id: id.to_owned(), label: label.to_owned(), kind: None }
}

fn permission_option(index: usize, label: &str, kind: &str) -> AskOption {
    AskOption { id: index.to_string(), label: label.to_owned(), kind: Some(kind.to_owned()) }
}

fn ask(kind: AskKind, question: &str, options: Vec<AskOption>) -> Ask {
    Ask { surface: "ask-1".to_owned(), kind, question: question.to_owned(), options }
}

fn audience() -> Ask {
    ask(
        AskKind::Choice { allows_text: true },
        "Quelle AUDIENCE ?",
        vec![option("opt-a", "Comité"), option("opt-b", "Board")],
    )
}

fn confirm_ask() -> Ask {
    ask(AskKind::Confirm, "Remplacer le fichier ?", vec![])
}

fn permission_ask() -> Ask {
    ask(
        AskKind::Permission,
        "Run a command?",
        vec![
            permission_option(0, "Always allow", "allow_always"),
            permission_option(1, "Allow", "allow_once"),
            permission_option(2, "Reject", "reject_once"),
        ],
    )
}

fn rule(pattern: &str) -> AnswerRule {
    AnswerRule { pattern: pattern.to_owned(), choice: None, confirm: None, text: None }
}

fn with_choice(pattern: &str, choice: &str) -> AnswerRule {
    AnswerRule { choice: Some(choice.to_owned()), ..rule(pattern) }
}

fn with_text(pattern: &str, text: &str) -> AnswerRule {
    AnswerRule { text: Some(text.to_owned()), ..rule(pattern) }
}

fn with_confirm(pattern: &str, confirm: bool) -> AnswerRule {
    AnswerRule { confirm: Some(confirm), ..rule(pattern) }
}

fn decide(rules: Vec<AnswerRule>, defaults: Defaults, ask: &Ask) -> Result<Decision, ReplayError> {
    Answerer::new(rules, defaults).decide(ask)
}

fn surface(name: &str) -> Value {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/replay/surfaces").join(format!("{name}.json"));
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

#[test]
fn answerer_rule_matches_folded_substring_picks_option_id() {
    let d = decide(vec![with_choice("audience", "board")], Defaults::default(), &audience()).expect("decision");
    assert_that!(d.action.as_str()).is_equal_to("choose");
    assert_that!(d.context.get("choice")).is_equal_to(Some(&json!("opt-b")));
    assert_that!(d.flagged).is_false();
    assert_that!(d.rule).is_equal_to(Some(0));
    assert_that!(d.surface.as_str()).is_equal_to("ask-1");
}

#[test]
fn answerer_kind_keyword_rule_answers_every_confirm() {
    let mut answerer = Answerer::new(vec![with_confirm("confirm", false)], Defaults::default());
    for _ in 0..2 {
        let d = answerer.decide(&confirm_ask()).expect("decision");
        assert_that!(d.action.as_str()).is_equal_to("confirm");
        assert_that!(d.context.get("confirmed")).is_equal_to(Some(&json!(false)));
        assert_that!(d.flagged).is_false();
    }
}

#[test]
fn answerer_rule_used_once_second_ask_falls_back_flagged() {
    let mut answerer = Answerer::new(vec![with_confirm("fichier", false)], Defaults::default());
    let first = answerer.decide(&confirm_ask()).expect("first");
    assert_that!(first.context.get("confirmed")).is_equal_to(Some(&json!(false)));
    let second = answerer.decide(&confirm_ask()).expect("second");
    assert_that!(second.context.get("confirmed")).is_equal_to(Some(&json!(true)));
    assert_that!(second.flagged).is_true();
    assert_that!(second.rule).is_none();
}

#[test]
fn answerer_choice_index_out_of_range_is_not_offered() {
    let err = decide(vec![with_choice("audience", "2")], Defaults::default(), &audience()).expect_err("refused");
    assert_that!(err.kind()).is_equal_to(ReplayErrorKind::ChoiceNotOffered);
}

#[test]
fn answerer_choice_index_picks_zero_based_option() {
    let d = decide(vec![with_choice("audience", "1")], Defaults::default(), &audience()).expect("decision");
    assert_that!(d.context.get("choice")).is_equal_to(Some(&json!("opt-b")));
}

#[test]
fn answerer_choice_not_offered_names_labels() {
    let err = decide(vec![with_choice("audience", "Press")], Defaults::default(), &audience()).expect_err("refused");
    assert_that!(err.kind()).is_equal_to(ReplayErrorKind::ChoiceNotOffered);
    assert_that!(err.args()).contains(("labels", "Comité, Board".to_owned()));
}

#[test]
fn answerer_text_rule_on_confirm_is_kind_mismatch() {
    let err = decide(vec![with_text("fichier", "oui")], Defaults::default(), &confirm_ask()).expect_err("refused");
    assert_that!(err.kind()).is_equal_to(ReplayErrorKind::RuleKindMismatch);
}

#[test]
fn answerer_text_rule_on_permission_is_kind_mismatch() {
    let err = decide(vec![with_text("command", "oui")], Defaults::default(), &permission_ask()).expect_err("refused");
    assert_that!(err.kind()).is_equal_to(ReplayErrorKind::RuleKindMismatch);
}

#[test]
fn answerer_text_rule_on_choice_without_text_is_kind_mismatch() {
    let closed = ask(AskKind::Choice { allows_text: false }, "Quelle audience ?", vec![option("a", "Board")]);
    let err = decide(vec![with_text("audience", "Board")], Defaults::default(), &closed).expect_err("refused");
    assert_that!(err.kind()).is_equal_to(ReplayErrorKind::RuleKindMismatch);
}

#[test]
fn answerer_text_rule_on_choice_with_text_answers_text() {
    let d = decide(vec![with_text("audience", "le comité")], Defaults::default(), &audience()).expect("decision");
    assert_that!(d.action.as_str()).is_equal_to("answer");
    assert_that!(d.context.get("text")).is_equal_to(Some(&json!("le comité")));
}

#[test]
fn answerer_text_ask_with_rule_answers_text() {
    let text = ask(AskKind::Text, "Quel titre ?", vec![]);
    let d = decide(vec![with_text("text", "Bilan")], Defaults::default(), &text).expect("decision");
    assert_that!(d.action.as_str()).is_equal_to("answer");
    assert_that!(d.context.get("text")).is_equal_to(Some(&json!("Bilan")));
}

#[test]
fn answerer_text_ask_without_rule_is_unanswered() {
    let text = ask(AskKind::Text, "Quel titre ?", vec![]);
    let err = decide(vec![], Defaults::default(), &text).expect_err("unanswered");
    assert_that!(err.kind()).is_equal_to(ReplayErrorKind::UnansweredAsk);
}

#[test]
fn answerer_confirm_without_rule_uses_default_flagged() {
    let d = decide(vec![], Defaults::default(), &confirm_ask()).expect("decision");
    assert_that!(d.context.get("confirmed")).is_equal_to(Some(&json!(true)));
    assert_that!(d.flagged).is_true();
    let refuse = Defaults { confirm: Toggle::Refuse, ..Defaults::default() };
    let d = decide(vec![], refuse, &confirm_ask()).expect("decision");
    assert_that!(d.context.get("confirmed")).is_equal_to(Some(&json!(false)));
}

#[test]
fn answerer_choice_default_flag_picks_first_option_flagged() {
    let d = decide(vec![], Defaults::default(), &audience()).expect("decision");
    assert_that!(d.context.get("choice")).is_equal_to(Some(&json!("opt-a")));
    assert_that!(d.flagged).is_true();
}

#[test]
fn answerer_choice_default_fail_is_unanswered() {
    let fail = Defaults { choice: ChoiceDefault::Fail, ..Defaults::default() };
    let err = decide(vec![], fail, &audience()).expect_err("unanswered");
    assert_that!(err.kind()).is_equal_to(ReplayErrorKind::UnansweredAsk);
}

#[test]
fn answerer_choice_without_options_is_unanswered() {
    let empty = ask(AskKind::Choice { allows_text: true }, "Quelle audience ?", vec![]);
    let err = decide(vec![], Defaults::default(), &empty).expect_err("unanswered");
    assert_that!(err.kind()).is_equal_to(ReplayErrorKind::UnansweredAsk);
}

#[test]
fn answerer_permission_default_picks_allow_once_flagged() {
    let d = decide(vec![], Defaults::default(), &permission_ask()).expect("decision");
    assert_that!(d.action.as_str()).is_equal_to("permission");
    assert_that!(d.context.get("index")).is_equal_to(Some(&json!(1)));
    assert_that!(d.flagged).is_true();
    let reject = Defaults { permission: Toggle::Refuse, ..Defaults::default() };
    let d = decide(vec![], reject, &permission_ask()).expect("decision");
    assert_that!(d.context.get("index")).is_equal_to(Some(&json!(2)));
}

#[test]
fn answerer_permission_rule_picks_by_label() {
    let d =
        decide(vec![with_choice("permission", "reject")], Defaults::default(), &permission_ask()).expect("decision");
    assert_that!(d.context.get("index")).is_equal_to(Some(&json!(2)));
    assert_that!(d.flagged).is_false();
}

#[test]
fn ask_from_surface_report_is_none() {
    let mut report = surface("choice");
    report["question"] = json!(false);
    assert_that!(Ask::from_surface(&report)).is_none();
}

#[test]
fn ask_from_surface_permission_without_kind_is_none() {
    for broken in [json!(null), json!("sometimes")] {
        let mut permission = surface("permission");
        let components = &mut permission["messages"][1]["updateComponents"]["components"];
        let button = components.as_array_mut().and_then(|c| c.iter_mut().find(|c| c["id"] == "option-1"));
        let context = &mut button.expect("button")["action"]["event"]["context"];
        if broken.is_null() {
            context.as_object_mut().expect("context").remove("kind");
        } else {
            context["kind"] = broken;
        }
        assert_that!(Ask::from_surface(&permission)).is_none();
    }
}

#[test]
fn ask_from_surface_unknown_prefix_is_none() {
    let mut odd = surface("choice");
    odd["id"] = json!("weird-1");
    assert_that!(Ask::from_surface(&odd)).is_none();
}

#[test]
fn ask_from_surface_permission_prefix_reads_kinds() {
    let ask = Ask::from_surface(&surface("permission")).expect("permission");
    assert_that!(ask.kind).is_equal_to(AskKind::Permission);
    let kinds: Vec<_> = ask.options.iter().map(|o| o.kind.clone().unwrap_or_default()).collect();
    assert_that!(kinds).is_equal_to(
        ["allow_always", "allow_once", "reject_once", "allow_once", "reject_always"].map(str::to_owned).to_vec(),
    );
}
