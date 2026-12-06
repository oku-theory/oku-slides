//! What a write tool's reply adds after the write (`oku_slides_session::lint::WriteCheck`): the render
//! left identical, the slide lint's warnings, the slide numbers when they moved.

use oku_slides_session::lint::WriteCheck;
use serde_json::{Value, json};

/// Warnings a reply lists; the others are counted in `more_warnings`.
pub(crate) const MAX_WARNINGS: usize = 8;

/// `reply` with `check`: `unchanged` (one line), `warnings` (at most [`MAX_WARNINGS`], the rest
/// counted in `more_warnings`) and `slides`, each when present, marked `untrusted`: they quote
/// deck text. Unchanged when there is nothing to tell.
pub(crate) fn with_checks(mut reply: Value, check: WriteCheck) -> Value {
    if check.is_empty() {
        return reply;
    }
    let WriteCheck { unchanged, mut warnings, slides } = check;
    let Some(fields) = reply.as_object_mut() else { return reply };
    fields.insert("untrusted".into(), json!(true));
    if let Some(unchanged) = unchanged {
        fields.insert("unchanged".into(), json!(unchanged));
    }
    if !warnings.is_empty() {
        let more = warnings.len().saturating_sub(MAX_WARNINGS);
        warnings.truncate(MAX_WARNINGS);
        fields.insert("warnings".into(), json!(warnings));
        if more > 0 {
            fields.insert("more_warnings".into(), json!(more));
        }
    }
    if let Some(slides) = slides {
        fields.insert("slides".into(), json!(slides));
    }
    reply
}

#[cfg(test)]
#[path = "lint_reply_tests.rs"]
mod lint_reply_tests;
