//! t-1823: an instruction sent during a turn was lost when that turn then failed. The actor keeps
//! it to play next, but a failed prompt request dropped it with the turn: here the agent dies once
//! the instruction stops its turn, and the instruction must still play, on a relaunched agent.

use serde_json::json;
use speculoos::prelude::*;

use crate::common::{cmd, logged, stack_with_sink_and_log, wait_for, wait_turn_done};

#[tokio::test(flavor = "multi_thread")]
async fn issue_1823_prompt_kept_when_the_turn_fails() {
    let script = json!({ "by_prompt": {
        "attends puis plante": { "wait_cancel": true, "crash": true },
        "et ensuite": { "chunks": ["Me voilà."] }
    } });
    let (stack, rx, log) = stack_with_sink_and_log(script, &["t-1"]).await;
    let prompt = |text: &str| {
        let asked = json!({ "cmd": "prompt", "tab": "t-1", "text": text });
        stack.handle(cmd(asked)).unwrap_or_else(|e| panic!("prompt: {e}"));
    };
    prompt("attends puis plante");
    // The agent is in the turn: the next instruction stops it, and the agent dies.
    wait_for(&rx, |_| !logged(&log, "session/prompt").is_empty()).await;
    prompt("et ensuite");
    wait_turn_done(&rx, "t-1", 2).await;
    let asked: Vec<String> = logged(&log, "session/prompt").iter().map(ToString::to_string).collect();
    assert_that!(asked.last().is_some_and(|p| p.contains("et ensuite"))).is_true();
}
