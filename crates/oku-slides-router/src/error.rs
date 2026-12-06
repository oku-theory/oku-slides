//! Router errors.

use std::path::PathBuf;

use oku_slides_platform::models::DownloadError;
use snafu::{Backtrace, Snafu};

/// What went wrong loading or running a router model; opaque, boxed to stay small.
#[derive(Debug, Snafu)]
pub struct RouterError(Box<RouterInner>);

/// The causes behind a [`RouterError`].
#[derive(Debug, Snafu)]
#[snafu(visibility(pub(crate)))]
pub(crate) enum RouterInner {
    /// A model file could not be opened.
    #[snafu(display("cannot open {}", path.display()))]
    Open {
        /// The file.
        path: PathBuf,
        /// Why.
        source: std::io::Error,
        /// Where.
        backtrace: Backtrace,
    },
    /// candle refused the model or a tensor operation failed.
    #[snafu(display("candle"))]
    Candle {
        /// Why.
        source: candle_core::Error,
        /// Where.
        backtrace: Backtrace,
    },
    /// The tokenizer file could not be read or the text not encoded.
    #[snafu(display("tokenizer: {message}"))]
    Tokenizer {
        /// Why, as the tokenizer says it.
        message: String,
        /// Where.
        backtrace: Backtrace,
    },
    /// The model files could not be downloaded.
    #[snafu(display("download"))]
    Download {
        /// Why.
        source: DownloadError,
        /// Where.
        backtrace: Backtrace,
    },
    /// "simple" and "complex" start with the same token, so the logits cannot tell them apart.
    #[snafu(display("the answer words share the token {id}"))]
    SameToken {
        /// The shared token.
        id: u32,
        /// Where.
        backtrace: Backtrace,
    },
    /// An answer token is not among the logits.
    #[snafu(display("token {id} is outside the logits"))]
    OutsideLogits {
        /// The token.
        id: u32,
        /// Where.
        backtrace: Backtrace,
    },
    /// The router thread could not start.
    #[snafu(display("cannot start the router thread"))]
    Spawn {
        /// Why.
        source: std::io::Error,
        /// Where.
        backtrace: Backtrace,
    },
    /// The model is not available: its setup failed earlier, with this reason.
    #[snafu(display("router model unavailable: {message}"))]
    Unavailable {
        /// The earlier failure, as it was reported.
        message: String,
        /// Where.
        backtrace: Backtrace,
    },
}
