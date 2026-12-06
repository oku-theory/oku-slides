//! Oku Slides turn router: a small local LLM, run with candle, tells simple turns from complex ones.
//!
//! One prefill pass over a prompt, no generation: the caller compares the next-token logits of the
//! answer words. The pure decisions (hard rules, prompt, logits to route) live apart from the model loader.

pub mod arch;
pub mod decide;
pub mod error;
pub mod facts;
pub mod files;
pub mod router;

pub use arch::{Loaded, chat_prompt};
pub use decide::{Fallback, Role, Route, RouteReason, decide};
pub use error::RouterError;
pub use facts::{HardRule, LONG_CHARS, TurnFacts, hard_rule, prompt};
pub use router::{APP_BUDGET, Backend, Router};
