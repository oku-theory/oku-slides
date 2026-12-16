//! A latch shared by clones: a target that failed is not tried again until re-armed.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

/// Whether a target was given up; clones share the state.
#[derive(Debug, Clone, Default)]
pub(crate) struct GiveUp(Arc<AtomicBool>);

impl GiveUp {
    /// Whether the target was given up.
    pub(crate) fn given_up(&self) -> bool {
        self.0.load(Ordering::Acquire)
    }

    /// Gives the target up; `true` only for the first call.
    pub(crate) fn give_up(&self) -> bool {
        !self.0.swap(true, Ordering::AcqRel)
    }

    /// Takes the target back: it is tried again.
    pub(crate) fn rearm(&self) {
        self.0.store(false, Ordering::Release);
    }
}

#[cfg(test)]
#[path = "give_up_tests.rs"]
mod give_up_tests;
