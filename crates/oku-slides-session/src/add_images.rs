//! Images dropped or pasted on a slide: placed by the caller's ops, in one undo step.
//!
//! The images are checked as pasted ones (`[paste]` bounds, magic) but never enter the agent's
//! draft: their bytes are held aside for this apply only, as a paste between tabs carries its
//! assets, and `embed_op_assets` takes those the ops cite into the bundle.

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use oku_slides_core::Op;

use crate::agent::{PasteReason, Upload, base64_len};
use crate::error::PasteSnafu;
use crate::request_cap::ADD_IMAGES_BASE64;
use crate::{Result, Session};

impl Session {
    /// Applies `ops`, named `label`, with the `images` (base64) they cite as new assets.
    ///
    /// An image no op cites is not kept. Whether it succeeds or not, nothing stays held aside;
    /// an asset already held (a paste's) or already in the bundle is left as it was.
    ///
    /// # Errors
    /// - `InHistory` while browsing history.
    /// - `Paste` with `TooManyImages` past `[paste] max_draft_images`.
    /// - `Paste` with `TooLarge` past `AttachLimits::slide_image_bytes` for one image or
    ///   `slide_images_bytes` together, checked on the base64 before decoding.
    /// - `Paste` with `Unreadable` for invalid base64 or an unreadable header, `NotAnImage` for
    ///   anything but a PNG, JPEG, GIF or WebP image, `TooManyPixels` past `[paste]` pixels.
    /// - Else as `apply_folding`.
    pub(crate) fn add_images(&mut self, label: &str, images: &[String], ops: Vec<Op>) -> Result<()> {
        self.ensure_editable()?;
        let refuse = |reason: PasteReason| PasteSnafu { reason }.build();
        let limits = self.attachments.limits();
        if images.len() > limits.max_draft_images {
            return Err(refuse(PasteReason::TooManyImages).into());
        }
        let encoded_max = base64_len(self.attachments.ui_limits().slide_image_bytes);
        if images.iter().map(String::len).fold(0, usize::saturating_add) > ADD_IMAGES_BASE64 {
            return Err(refuse(PasteReason::TooLarge).into());
        }
        // Every image is checked before any is held: a refusal holds nothing.
        let mut uploads = Vec::with_capacity(images.len());
        for image in images {
            if image.len() > encoded_max {
                return Err(refuse(PasteReason::TooLarge).into());
            }
            let bytes = STANDARD.decode(image).map_err(|_| refuse(PasteReason::Unreadable))?;
            let upload = Upload::new(bytes, "");
            self.attachments.checked_image(&upload).map_err(refuse)?;
            uploads.push(upload);
        }
        // Only the ids held here are released: a paste's held assets wait for their own op.
        let mut fresh = Vec::new();
        for upload in uploads {
            let id = upload.id().to_owned();
            if self.carried.contains_key(&id) || self.doc.sources.assets.contains_key(&id) {
                continue;
            }
            self.carried.insert(id.clone(), upload.into_bytes());
            fresh.push(id);
        }
        let applied = self.apply_folding(label, ops, None);
        // The cited ones went into the bundle; the others are not kept.
        for id in fresh {
            self.carried.remove(&id);
        }
        applied
    }
}

#[cfg(test)]
#[path = "add_images_tests.rs"]
mod add_images_tests;
