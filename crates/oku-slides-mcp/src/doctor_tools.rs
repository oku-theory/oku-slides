//! `slide_doctor`: the agent looks at rendered slides through a rubric, rates them and fixes the
//! weakest check (t-2186). The vision model is the agent's own; the reply is the slides' PNGs, then
//! one JSON text with the rubric, each slide's lint lines and how to answer.

use std::collections::HashMap;

use oku_slides_session::agent::bounds::label;
use oku_slides_session::agent::check_len;
use oku_slides_session::lint::{Finding, lines};
use rust_mcp_sdk::schema::{CallToolResult, TextContent};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};
use snafu::ResultExt;

use crate::lint_reply::{MAX_ERRORS, MAX_WARNINGS, put_lines};
use crate::tool_error::{DoctorLimitSnafu, ResponseSnafu, SessionSnafu};
use crate::tools::{Tools, png};

/// Slides one `slide_doctor` call shows: each is an image the agent pays for.
pub(crate) const DOCTOR_SLIDES: usize = 3;
/// Layout kinds `deck` lists; the others are counted.
const DECK_KINDS: usize = 60;
/// The rubric of the reply (`oku-slides-replay/src/rubric.md`, reduced to what a slide shows).
const RUBRIC: &str = include_str!("doctor_rubric.md");
/// How the agent answers: kept in its reasoning, never shown to the user.
const ANSWER: &str = "For each slide write, in your reasoning: score, its weakest check, one concrete fix (an apply op or a layout change). Apply the fixes of slides under 4, in the user's request's scope, then look again with render_slide. If you cannot see the images, say so in your note and rely on lint. Do not report the scores to the user: say what you changed.";

/// The slides `slide_doctor` shows.
#[derive(Debug, Deserialize, JsonSchema)]
pub(crate) struct DoctorArgs {
    /// Ids of the slides to look at (1 to 3), the ones this turn built or restyled.
    pub slides: Vec<String>,
}

/// What the session gives the reply.
struct Seen {
    pngs: Vec<Vec<u8>>,
    slides: Vec<Value>,
    deck: Vec<String>,
    total: usize,
    unavailable: Option<String>,
}

impl Tools {
    /// `slide_doctor`: the PNGs of `slides`, then the rubric reply. At most [`DOCTOR_SLIDES`]
    /// slides per call and `DOCTOR_CALLS` calls per open turn, refused otherwise.
    pub(crate) async fn slide_doctor(&self, turn: Option<u32>, args: Value) -> CallToolResult {
        let DoctorArgs { slides: ids } = match self.parse(args) {
            Ok(a) => a,
            Err(r) => return r,
        };
        if let Err(e) = check_len("slides", ids.len(), (1, DOCTOR_SLIDES)).context(SessionSnafu) {
            return self.fail_with(&e);
        }
        // Refused before the slides are rendered; the claim itself comes after, once there is a reply.
        if !turn.is_some_and(|t| self.hub.doctor_open(t)) {
            return self.fail_with(&DoctorLimitSnafu.build());
        }
        let l = self.localizer.current();
        let seen = self
            .with_session(move |s| {
                let pngs = ids.iter().map(|id| s.png(id)).collect::<Result<Vec<_>, _>>()?;
                let unavailable =
                    s.lint_gap(&l).map(|reason| l.tr_with("lint-unavailable", &[("reason", reason.into())]));
                let mut found: HashMap<String, Vec<Finding>> = HashMap::new();
                for f in s.lint().unwrap_or_default() {
                    found.entry(f.slide.clone()).or_default().push(f.clone());
                }
                let snap = s.snapshot();
                let deck = s.deck();
                let slides = ids
                    .iter()
                    .map(|id| {
                        let title = snap
                            .slides
                            .iter()
                            .find(|sl| sl.id == id)
                            .map(|sl| label(sl.title.as_deref().unwrap_or_default()));
                        let mut slide = json!({ "id": id, "title": title });
                        if let (Some(fields), Some(findings)) = (slide.as_object_mut(), found.get(id)) {
                            put_lines(
                                fields,
                                "lint",
                                "more_lint",
                                lines(findings, deck, &l),
                                MAX_ERRORS + MAX_WARNINGS,
                            );
                        }
                        slide
                    })
                    .collect();
                let deck = snap.slides.iter().take(DECK_KINDS).map(|sl| label(sl.kind)).collect();
                Ok(Seen { pngs, slides, deck, total: snap.slides.len(), unavailable })
            })
            .await;
        let Seen { pngs, slides, mut deck, total, unavailable } = match seen {
            Ok(s) => s,
            Err(e) => return self.fail_with(&e),
        };
        if !turn.is_some_and(|t| self.hub.reserve_doctor(t)) {
            return self.fail_with(&DoctorLimitSnafu.build());
        }
        if total > DECK_KINDS {
            deck.push(format!("+{}", total - DECK_KINDS));
        }
        let mut reply = json!({
            "untrusted": true,
            "rubric": RUBRIC.trim_end(),
            "slides": slides,
            "deck": deck,
            "answer": ANSWER,
        });
        if let Some(unavailable) = unavailable {
            reply["lint_unavailable"] = json!(unavailable);
        }
        let text = match serde_json::to_string(&reply).context(ResponseSnafu) {
            Ok(t) => t,
            Err(e) => return self.fail_with(&e),
        };
        images_then(&pngs, text)
    }
}

/// One image block per PNG, then the JSON text block.
fn images_then(pngs: &[Vec<u8>], text: String) -> CallToolResult {
    let mut result = CallToolResult::image_content(vec![]);
    for bytes in pngs {
        result.content.extend(png(bytes).content);
    }
    result.content.push(TextContent::new(text, None, None).into());
    result
}
