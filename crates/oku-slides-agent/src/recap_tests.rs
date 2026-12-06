use speculoos::prelude::*;

use super::*;

const FRAMING: &str = "Turns another agent handled:";

#[test]
fn recap_lists_the_other_targets_turns_since_its_last_turn() {
    let mut log = TurnLog::default();
    log.push("bis", "first ask", "first reply");
    log.push("faux", "second ask", "second reply");
    log.push("faux", "third ask", "third reply");
    let recap = log.recap_for("bis", FRAMING);
    assert_that!(recap).is_equal_to(Some(
        "Turns another agent handled:\n\nUser: second ask\nAgent: second reply\n\nUser: third ask\nAgent: third reply"
            .to_owned(),
    ));
}

#[test]
fn recap_for_a_target_that_never_ran_lists_every_turn() {
    let mut log = TurnLog::default();
    log.push("faux", "ask", "reply");
    assert_that!(log.recap_for("bis", FRAMING))
        .is_equal_to(Some("Turns another agent handled:\n\nUser: ask\nAgent: reply".to_owned()));
}

#[test]
fn recap_caps_20_turns_and_cuts_replies_to_600_chars() {
    let mut log = TurnLog::default();
    for n in 0..25 {
        log.push("faux", &format!("ask {n}"), &"r".repeat(700));
    }
    let recap = log.recap_for("bis", FRAMING).unwrap_or_default();
    assert_that!(recap.matches("User: ").count()).is_equal_to(20);
    assert_that!(recap.contains("User: ask 4\n")).is_false();
    assert_that!(recap.contains("User: ask 5\n")).is_true();
    let reply = format!("Agent: {}…", "r".repeat(600));
    assert_that!(recap.contains(&format!("{reply}\n\n"))).is_true();
    assert_that!(recap.contains(&"r".repeat(601))).is_false();
}

#[test]
fn recap_keeps_the_users_whole_text() {
    let mut log = TurnLog::default();
    let ask = "u".repeat(700);
    log.push("faux", &ask, "reply");
    let recap = log.recap_for("bis", FRAMING).unwrap_or_default();
    assert_that!(recap.contains(&format!("User: {ask}\n"))).is_true();
}

#[test]
fn recap_is_none_when_the_target_ran_last() {
    let mut log = TurnLog::default();
    log.push("faux", "ask", "reply");
    log.push("bis", "ask", "reply");
    assert_that!(log.recap_for("bis", FRAMING)).is_none();
}

#[test]
fn recap_of_an_empty_log_is_none() {
    assert_that!(TurnLog::default().recap_for("bis", FRAMING)).is_none();
}

#[test]
fn turn_log_is_empty_until_a_turn_is_pushed_and_after_clear() {
    let mut log = TurnLog::default();
    assert_that!(log.is_empty()).is_true();
    log.push("faux", "ask", "reply");
    assert_that!(log.is_empty()).is_false();
    log.clear();
    assert_that!(log.is_empty()).is_true();
}

#[test]
fn reply_text_keeps_the_text_after_the_last_tool_call() {
    let mut reply = ReplyText::default();
    reply.chunk("Looking ");
    reply.chunk("at it.");
    reply.tool_call();
    reply.chunk(" Done: the title is bigger. ");
    assert_that!(reply.finish()).is_equal_to("Done: the title is bigger.".to_owned());
}

#[test]
fn reply_text_ending_on_a_tool_call_keeps_the_last_text() {
    let mut reply = ReplyText::default();
    reply.chunk("Changing the title.");
    reply.tool_call();
    assert_that!(reply.finish()).is_equal_to("Changing the title.".to_owned());
}
