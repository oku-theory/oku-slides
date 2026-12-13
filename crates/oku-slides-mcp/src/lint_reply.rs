//! What a write tool's reply adds after the write (`oku_slides_session::lint::WriteCheck`): the render
//! left identical, the slide lint's errors (blocking) and warnings (advisory), the slide numbers
//! when they moved.

use oku_slides_session::lint::WriteCheck;
use serde_json::{Value, json};

/// Errors a reply lists; the others are counted in `more_errors`.
pub(crate) const MAX_ERRORS: usize = 8;
/// Warnings a reply lists; the others are counted in `more_warnings`.
pub(crate) const MAX_WARNINGS: usize = 8;

/// Puts `lines` under `key` (at most `max`, the rest counted under `more`), when there are any.
pub(crate) fn put_lines(
    fields: &mut serde_json::Map<String, Value>,
    key: &str,
    more: &str,
    mut lines: Vec<String>,
    max: usize,
) {
    if lines.is_empty() {
        return;
    }
    let left = lines.len().saturating_sub(max);
    lines.truncate(max);
    fields.insert(key.into(), json!(lines));
    if left > 0 {
        fields.insert(more.into(), json!(left));
    }
}

/// `reply` with `check`: `unchanged` (one line), `errors` (at most [`MAX_ERRORS`], the rest counted
/// in `more_errors`), `warnings` (at most [`MAX_WARNINGS`], the rest counted in `more_warnings`)
/// `lint_unavailable` (the lint could not run: the write is done all the same) and `slides`, each when present, marked `untrusted`: they quote
/// deck text. Unchanged when there is nothing to tell.
pub(crate) fn with_checks(mut reply: Value, check: WriteCheck) -> Value {
    if check.is_empty() {
        return reply;
    }
    let WriteCheck { unchanged, errors, warnings, unavailable, slides } = check;
    let Some(fields) = reply.as_object_mut() else { return reply };
    fields.insert("untrusted".into(), json!(true));
    if let Some(unchanged) = unchanged {
        fields.insert("unchanged".into(), json!(unchanged));
    }
    put_lines(fields, "errors", "more_errors", errors, MAX_ERRORS);
    put_lines(fields, "warnings", "more_warnings", warnings, MAX_WARNINGS);
    if let Some(unavailable) = unavailable {
        fields.insert("lint_unavailable".into(), json!(unavailable));
    }
    if let Some(slides) = slides {
        fields.insert("slides".into(), json!(slides));
    }
    reply
}

#[cfg(test)]
#[path = "lint_reply_tests.rs"]
mod lint_reply_tests;
