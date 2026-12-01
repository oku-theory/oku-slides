//! Contract between the session's surfaces and the replay's reading of them: each question surface
//! the real builders make equals its fixture and is read by `Ask::from_surface` as expected, and
//! each turn surface or patch tells the turn's start and end.

use std::path::Path;

use oku_slides_a2ui::ChoiceOption;
use oku_slides_i18n::Localizer;
use oku_slides_replay::{Ask, AskKind};
use oku_slides_session::agent::forms::{self, Anchor, AskChoice, PermissionChoice, PermissionKind};
use oku_slides_session::agent::turn_view::{turn_data, turn_patches, turn_surface};
use oku_slides_session::agent::{TurnState, TurnView};
use serde_json::{Value, json};
use speculoos::prelude::*;

use super::events::{Signal, TabEvent};

fn l() -> Localizer {
    Localizer::new(Some("en"))
}

fn options() -> Vec<ChoiceOption> {
    vec![
        ChoiceOption { id: "opt-a".into(), label: "Board".into(), hint: None },
        ChoiceOption { id: "opt-b".into(), label: "Investors".into(), hint: Some("formal".into()) },
    ]
}

fn choice_spec(options: Vec<ChoiceOption>, anchor: Option<Anchor>) -> AskChoice {
    AskChoice { question: "Which audience?".into(), options, anchor }
}

fn fixture(name: &str) -> Value {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/replay/surfaces").join(format!("{name}.json"));
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn json(surface: &forms::Surface) -> Value {
    serde_json::to_value(surface).unwrap_or_else(|e| panic!("surface: {e}"))
}

fn labels(ask: &Ask) -> Vec<&str> {
    ask.options.iter().map(|o| o.label.as_str()).collect()
}

fn permission_options() -> Vec<PermissionChoice> {
    vec![
        PermissionChoice { name: "Always allow".into(), kind: PermissionKind::AllowAlways },
        PermissionChoice { name: "Allow".into(), kind: PermissionKind::AllowOnce },
        PermissionChoice { name: "Reject".into(), kind: PermissionKind::RejectOnce },
        PermissionChoice { name: "Allow too".into(), kind: PermissionKind::AllowOnce },
        PermissionChoice { name: "Never".into(), kind: PermissionKind::RejectAlways },
    ]
}

fn checked(name: &str, surface: &forms::Surface) -> Ask {
    let wire = json(surface);
    assert_that!(wire).is_equal_to(fixture(name));
    Ask::from_surface(&wire).unwrap_or_else(|| panic!("{name}: not read as an ask"))
}

#[test]
fn wire_choice_is_read_with_option_ids() {
    let ask = checked("choice", &forms::choice("ask-1", &choice_spec(options(), None), &l()));
    assert_that!(ask.kind).is_equal_to(AskKind::Choice { allows_text: true });
    assert_that!(ask.question.as_str()).is_equal_to("Which audience?");
    assert_that!(labels(&ask)).is_equal_to(vec!["Board", "Investors"]);
    assert_that!(ask.options[1].id.as_str()).is_equal_to("opt-b");
}

#[test]
fn wire_anchored_choice_is_read_like_a_choice() {
    let anchor = Anchor { slide: "s-1".into(), owner: "e-1".into(), field: None };
    let ask = checked("choice-text", &forms::choice("ask-2", &choice_spec(options(), Some(anchor)), &l()));
    assert_that!(ask.kind).is_equal_to(AskKind::Choice { allows_text: true });
    assert_that!(labels(&ask)).is_equal_to(vec!["Board", "Investors"]);
}

#[test]
fn wire_choice_without_options_is_read_as_text() {
    let ask = checked("text", &forms::choice("ask-3", &choice_spec(vec![], None), &l()));
    assert_that!(ask.kind).is_equal_to(AskKind::Text);
    assert_that!(ask.options.is_empty()).is_true();
}

#[test]
fn wire_confirm_is_read_with_both_prefixes() {
    let surface = forms::confirm("ask-4", "Replace the file?", None, None, &l());
    let ask = checked("confirm", &surface);
    assert_that!(ask.kind).is_equal_to(AskKind::Confirm);
    assert_that!(ask.question.as_str()).is_equal_to("Replace the file?");
    let guard = forms::confirm("confirm-4", "Replace the file?", Some("Replace".into()), None, &l());
    let guarded = Ask::from_surface(&json(&guard)).expect("guard");
    assert_that!(guarded.kind).is_equal_to(AskKind::Confirm);
}

#[test]
fn wire_permission_is_read_in_the_agents_order() {
    let surface = forms::permission("permission-5", "Run a command?", &permission_options(), None, None, &l());
    let ask = checked("permission", &surface);
    assert_that!(ask.kind).is_equal_to(AskKind::Permission);
    assert_that!(labels(&ask)).is_equal_to(vec!["Always allow \u{b7} always", "Allow", "Reject", "Allow too", "Never"]);
    let kinds: Vec<_> = ask.options.iter().map(|o| o.kind.as_deref().unwrap_or_default()).collect();
    assert_that!(kinds).is_equal_to(vec!["allow_always", "allow_once", "reject_once", "allow_once", "reject_always"]);
}

#[test]
fn wire_answered_question_is_not_an_ask() {
    let frozen = forms::frozen_choice("ask-1", "Which audience?", Some("Board"), &l());
    assert_that!(Ask::from_surface(&json(&frozen))).is_none();
}

fn turn(state: TurnState) -> TurnView {
    TurnView {
        n: 7,
        prompt: "Add a title".into(),
        plan: Vec::new(),
        steps: Vec::new(),
        tools: 1,
        notes: 0,
        narration: String::new(),
        images: Vec::new(),
        documents: Vec::new(),
        state,
    }
}

/// The signals of the patch from a running turn to `state`, as the relay sends it.
fn ended(state: TurnState) -> Vec<Signal> {
    let sent = turn_data(&turn(TurnState::Running), &l());
    let data = turn_data(&turn(state), &l());
    let messages = serde_json::to_value(turn_patches(7, &sent, &data)).expect("patch");
    TabEvent::Mcp(json!({"kind": "surface_patch", "id": "turn-7", "messages": messages})).signals()
}

#[test]
fn wire_turn_surface_opening_is_read_as_opened() {
    let surface = serde_json::to_value(turn_surface(&turn(TurnState::Running), &l())).expect("surface");
    let signals = TabEvent::Mcp(json!({"kind": "surface", "surface": surface})).signals();
    assert_that!(signals).is_equal_to(vec![Signal::Opened(7)]);
}

#[test]
fn wire_turn_end_is_read_with_its_stop() {
    assert_that!(ended(TurnState::Done { secs: 2 }))
        .is_equal_to(vec![Signal::Ended { turn: 7, stop: "end_turn".into() }]);
    let stopped = TurnState::Stopped { stop: "max_tokens".into(), secs: 2 };
    assert_that!(ended(stopped)).is_equal_to(vec![Signal::Ended { turn: 7, stop: "max_tokens".into() }]);
}

#[test]
fn wire_turn_failure_is_read_with_its_message() {
    let failed = TurnState::Failed { message: "The agent refused.".into(), secs: 1 };
    assert_that!(ended(failed.clone()))
        .is_equal_to(vec![Signal::Failed { turn: 7, message: "The agent refused.".into() }]);
    let surface = serde_json::to_value(turn_surface(&turn(failed), &l())).expect("surface");
    let aloud = TabEvent::Mcp(json!({"kind": "surface", "surface": surface})).signals();
    assert_that!(aloud).is_equal_to(vec![Signal::Failed { turn: 7, message: "The agent refused.".into() }]);
}
