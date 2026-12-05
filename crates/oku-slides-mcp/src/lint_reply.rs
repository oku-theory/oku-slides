//! The slide lint's warnings in a write tool's reply (`oku_slides_session::lint`).

use serde_json::{Value, json};

/// Warnings a reply lists; the others are counted in `more_warnings`.
pub(crate) const MAX_WARNINGS: usize = 8;

/// `reply` with the change's lint `warnings` (at most [`MAX_WARNINGS`], the rest counted in
/// `more_warnings`), marked `untrusted`: they quote deck text. Unchanged when there are none.
pub(crate) fn with_warnings(mut reply: Value, mut warnings: Vec<String>) -> Value {
    if warnings.is_empty() {
        return reply;
    }
    let more = warnings.len().saturating_sub(MAX_WARNINGS);
    warnings.truncate(MAX_WARNINGS);
    if let Some(fields) = reply.as_object_mut() {
        fields.insert("untrusted".into(), json!(true));
        fields.insert("warnings".into(), json!(warnings));
        if more > 0 {
            fields.insert("more_warnings".into(), json!(more));
        }
    }
    reply
}

#[cfg(test)]
#[path = "lint_reply_tests.rs"]
mod lint_reply_tests;
