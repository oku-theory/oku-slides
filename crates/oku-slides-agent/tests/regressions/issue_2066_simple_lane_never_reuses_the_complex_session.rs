//! t-2066: both targets of one preset shared one ACP session and switched its model before each
//! turn, so each switch read the whole prefix cold. Each target now keeps a session of its own.

use oku_slides_router::{Backend, Router, RouterError};
use oku_slides_session::agent::AgentUi;
use serde_json::json;
use speculoos::prelude::*;

use crate::common::{Routed, Simple, logged, sessions_in, start_routed, wait_turn_ended};

/// Every turn the router decides is simple (the tab's first goes complex by rule).
struct AlwaysSimple;

impl Backend for AlwaysSimple {
    fn logits(&mut self, _prompt: &str) -> Result<(f32, f32), RouterError> {
        Ok((5.0, -5.0))
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn simple_turn_after_a_complex_one_opens_its_own_session() {
    let models = json!([{ "id": "big", "name": "Big" }, { "id": "small", "name": "Small" }]);
    let script = json!({ "models": models, "turns": [ { "chunks": ["Done."] } ] });
    let routed = Routed {
        complex_model: Some("big".to_owned()),
        simple: Simple::SamePreset(Some("small".to_owned())),
        router: Router::with_backend(AlwaysSimple),
    };
    let h = start_routed(script, routed).await;
    for text in ["Hello", "Make the title bigger"] {
        h.tab("t-1").agent.prompt(text.to_owned(), AgentUi::default());
        wait_turn_ended(h.tab("t-1")).await;
    }

    assert_that!(sessions_in(&h.log, "session/prompt")).is_equal_to(vec!["sess-1".to_owned(), "sess-2".to_owned()]);
    // The complex session never had its model changed.
    assert_that!(sessions_in(&h.log, "session/set_config_option")).is_equal_to(vec!["sess-2".to_owned()]);
    assert_that!(logged(&h.log, "session/new")).has_length(2);
}
