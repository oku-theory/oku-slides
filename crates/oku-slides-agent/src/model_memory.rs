//! The models each preset's agent offered last, kept in the data folder across launches.
//!
//! Only what the box lists before a session tells its models; never what a session is asked.

use std::path::{Path, PathBuf};

use oku_slides_platform::storage::{Storage, StorageError, StorageErrorKind};
use serde::{Deserialize, Serialize};
use snafu::{Backtrace, ResultExt, Snafu};

use crate::session_model::Remembered;

/// The file, in the data folder.
pub(crate) const MODELS_FILE: &str = "agent-models.json";

/// The most bytes read back: far above a few agents' model lists.
const MAX_BYTES: u64 = 1024 * 1024;

/// What the file holds: the remembered models, by preset id.
#[derive(Debug, Serialize, Deserialize)]
struct Stored<A> {
    agents: A,
}

/// The remembered models could not be read or written; only logged.
#[derive(Debug, Snafu)]
#[snafu(visibility(pub(crate)))]
pub(crate) enum MemoryError {
    #[snafu(display("cannot read the remembered agent models {}", path.display()))]
    Read { path: PathBuf, source: StorageError, backtrace: Backtrace },
    #[snafu(display("malformed remembered agent models {}", path.display()))]
    Parse { path: PathBuf, source: serde_json::Error, backtrace: Backtrace },
    #[snafu(display("cannot encode the remembered agent models"))]
    Encode { source: serde_json::Error, backtrace: Backtrace },
    #[snafu(display("cannot write the remembered agent models {}", path.display()))]
    Write { path: PathBuf, source: StorageError, backtrace: Backtrace },
}

/// The models remembered in `file`; nothing without the file. Blocks: reads the disk.
pub(crate) fn load(storage: &Storage, file: &Path) -> Result<Remembered, MemoryError> {
    let bytes = match storage.read_limited(file, MAX_BYTES) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == StorageErrorKind::NotFound => return Ok(Remembered::new()),
        Err(e) => return Err(e).context(ReadSnafu { path: file }),
    };
    let stored: Stored<Remembered> = serde_json::from_slice(&bytes).context(ParseSnafu { path: file })?;
    Ok(stored.agents)
}

/// Writes `remembered` into `file`, atomically. Blocks: writes the disk.
pub(crate) fn save(storage: &Storage, file: &Path, remembered: &Remembered) -> Result<(), MemoryError> {
    let bytes = serde_json::to_vec_pretty(&Stored { agents: remembered }).context(EncodeSnafu)?;
    storage.write_atomic(file, bytes).context(WriteSnafu { path: file })
}

#[cfg(test)]
#[path = "model_memory_tests.rs"]
mod model_memory_tests;
