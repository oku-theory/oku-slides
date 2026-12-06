//! The router model's files, pinned by commit, size and SHA-256.

use std::path::{Path, PathBuf};

use oku_slides_platform::models::PinnedFile;

/// The GGUF file of the model, in its folder.
pub const GGUF: &str = "Qwen3-0.6B-Q4_K_M.gguf";

/// The tokenizer file, in the model's folder.
pub const TOKENIZER: &str = "tokenizer.json";

/// Qwen3-0.6B, `Q4_K_M`, and its tokenizer. The official GGUF repository ships `Q8_0` only.
const FILES: [PinnedFile; 2] = [
    PinnedFile {
        repo: "unsloth/Qwen3-0.6B-GGUF",
        revision: "50968a4468ef4233ed78cd7c3de230dd1d61a56b",
        name: GGUF,
        sha256: Some("ac2d97712095a558e31573f62f466a3f9d93990898b0ec79d7c974c1780d524a"),
        size: 396_705_472,
    },
    PinnedFile {
        repo: "Qwen/Qwen3-0.6B",
        revision: "c1899de289a04d12100db370d81485cdf75e47ca",
        name: TOKENIZER,
        sha256: Some("aeb13307a71acd8fe81861d94ad54ab689df773318809eed3cbe794b4492dae4"),
        size: 11_422_654,
    },
];

/// The files to fetch.
#[must_use]
pub fn files() -> Vec<PinnedFile> {
    FILES.to_vec()
}

/// Expected total size in bytes, for the progress bar.
#[must_use]
pub fn total_size() -> u64 {
    FILES.iter().map(|f| f.size).sum()
}

/// The folder of the router model under `models_dir`.
#[must_use]
pub fn path(models_dir: &Path) -> PathBuf {
    models_dir.join("router--qwen3-0.6b")
}

#[cfg(test)]
#[path = "files_tests.rs"]
mod files_tests;
