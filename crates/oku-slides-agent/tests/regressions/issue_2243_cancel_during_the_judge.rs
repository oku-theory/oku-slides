//! t-2243: during the fulfilment judgement, the first command cut it and the turn stopped reading
//! its commands, so a cancel sent after a prompt stayed queued and the prompt still played; that
//! first command also sent `session/cancel` to the main session, idle since its reply.

use serde_json::{Value, json};
use speculoos::prelude::*;

use crate::common::{cmd, logged, stack_with_judge, wait_for, wait_turn_done};

const JUDGE: &str = "<oku-slides-request>";
const REVIEW: &str = "<oku-slides-deck-review>";
/// Two items: the judge checks it.
const TWO_ITEMS: &str = "Change le thème. Ajoute un pied de page.";

/// The last text block of every prompt the tab's agent got, the judge's and reviews left out.
fn agent_prompts(log: &std::path::Path) -> Vec<String> {
    logged(log, "session/prompt")
        .iter()
        .filter_map(|p| p["prompt"].as_array()?.last()?["text"].as_str().map(str::to_owned))
        .filter(|t| !t.starts_with(JUDGE) && !t.starts_with(REVIEW))
        .collect()
}

#[tokio::test(flavor = "multi_thread")]
async fn issue_2243_cancel_during_the_judge() {
    let set_theme = json!({ "tool": "apply", "args": { "ops": [{ "op": "set_theme", "theme": crate::common::theme_ref("pro") }] } });
    let script = json!({
        "by_prompt": {
            TWO_ITEMS: { "mcp": [set_theme] },
            "Explique la diapositive.": { "chunks": ["Voici."] },
            "Merci.": { "chunks": ["De rien."] },
        },
        "by_prefix": { JUDGE: { "delay_ms": 5_000, "chunks": ["{\"missing\":[]}"] }, REVIEW: { "chunks": ["Corrigé."] } },
    });
    let (stack, rx, log) = stack_with_judge(script, &["t-1"]).await;
    let send = |v: Value| stack.handle(cmd(v)).unwrap_or_else(|e| panic!("command: {e}"));
    send(json!({ "cmd": "prompt", "tab": "t-1", "text": TWO_ITEMS }));
    let asked = |p: &Value| p["prompt"].to_string().contains(JUDGE);
    wait_for(&rx, |_| logged(&log, "session/prompt").iter().any(asked)).await;
    send(json!({ "cmd": "prompt", "tab": "t-1", "text": "Explique la diapositive." }));
    send(json!({ "cmd": "cancel", "tab": "t-1" }));
    wait_turn_done(&rx, "t-1", 1).await;
    send(json!({ "cmd": "prompt", "tab": "t-1", "text": "Merci." }));
    wait_turn_done(&rx, "t-1", 2).await;
    // The cancel cleared the prompt sent before it, as during a reply.
    assert_that!(agent_prompts(&log)).is_equal_to(vec![TWO_ITEMS.to_owned(), "Merci.".to_owned()]);
    // The one session/cancel is the judge's own: the main session had ended its reply.
    assert_that!(logged(&log, "session/cancel")).has_length(1);
}
