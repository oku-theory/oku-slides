//! The image bank: `illustrations` (bundled, offline), `photo_search` and `photo_use` (Openverse).
//!
//! The two online tools ask the user first, every call, naming the host and what leaves the
//! app. A downloaded photo is attached to the tab like a pasted image (`Session::attach`), so it
//! meets the same size and type guards; the reply carries the credit line to pass on to the
//! image widget. What the service says (titles, creators) is data, marked `untrusted`.

use oku_slides_core::illustrations::ILLUSTRATIONS;
use oku_slides_session::agent::Upload;
use rust_mcp_sdk::schema::CallToolResult;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::json;
use snafu::ResultExt;

use crate::photos::{HOST, Licenses};
use crate::tool_error::PhotoSnafu;
use crate::tools::Tools;
use crate::{ConfirmAction, ConfirmAsk};

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct PhotoSearchArgs {
    /// What the photo shows, a few words in English work best.
    pub query: String,
    /// `free`: CC0 and public domain (default); `attribution`: also CC BY.
    #[serde(default)]
    pub licenses: Licenses,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct PhotoUseArgs {
    /// The `id` of a photo `photo_search` returned.
    pub id: String,
}

impl Tools {
    /// The bundled illustrations, for the image widget's `illustration` param.
    pub(crate) fn illustrations(&self) -> CallToolResult {
        let list: Vec<_> = ILLUSTRATIONS
            .iter()
            .map(|i| json!({ "name": i.name, "tags": i.tags, "description": i.description }))
            .collect();
        self.json_result(&json!({ "illustrations": list }))
    }

    pub(crate) async fn photo_search(&self, args: serde_json::Value) -> CallToolResult {
        let PhotoSearchArgs { query, licenses } = match self.parse(args) {
            Ok(a) => a,
            Err(r) => return r,
        };
        let message = self.localizer.current().tr_with(
            "mcp-photo-confirm-search",
            &[("host", HOST.into()), ("query", oku_slides_data::strip_controls(&query).into())],
        );
        if !self.hub.confirm(message, ConfirmAsk::Plain(ConfirmAction::Photos)).await {
            return self.denied();
        }
        match self.photos.search(&query, licenses).await.context(PhotoSnafu) {
            Ok(photos) => self.json_result(&json!({ "untrusted": true, "photos": photos })),
            Err(e) => self.fail_with(&e),
        }
    }

    pub(crate) async fn photo_use(&self, args: serde_json::Value) -> CallToolResult {
        let PhotoUseArgs { id } = match self.parse(args) {
            Ok(a) => a,
            Err(r) => return r,
        };
        let message = self.localizer.current().tr_with("mcp-photo-confirm-use", &[("host", HOST.into())]);
        if !self.hub.confirm(message, ConfirmAsk::Plain(ConfirmAction::Photos)).await {
            return self.denied();
        }
        let fetched = match self.photos.fetch(&id).await.context(PhotoSnafu) {
            Ok(f) => f,
            Err(e) => return self.fail_with(&e),
        };
        let upload = Upload::new(fetched.bytes, "");
        let attached = self.with_session(move |s| s.attach(upload, &[])).await;
        self.reply(attached, |image| {
            self.json_result(&json!({ "untrusted": true, "image": image, "photo": fetched.photo }))
        })
    }
}
