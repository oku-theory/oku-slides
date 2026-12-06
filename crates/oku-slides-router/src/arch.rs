//! The router model: Qwen3-0.6B (GGUF, quantized), the bake-off winner (see the spec).

use std::fs::File;
use std::path::Path;

use candle_core::quantized::gguf_file;
use candle_core::{DType, Device, Tensor};
use candle_transformers::models::quantized_qwen3;
use snafu::{OptionExt, ResultExt};
use tokenizers::Tokenizer;

use crate::error::{CandleSnafu, OpenSnafu, RouterError, TokenizerSnafu};

/// Wraps `user` in Qwen3's chat template (empty think block) and opens the assistant turn with
/// `answer_prefix`, so the next token is the answer.
#[must_use]
pub fn chat_prompt(user: &str, answer_prefix: &str) -> String {
    format!("<|im_start|>user\n{user}<|im_end|>\n<|im_start|>assistant\n<think>\n\n</think>\n\n{answer_prefix}")
}

/// The model with its tokenizer, ready to read next-token logits.
#[derive(Debug)]
pub struct Loaded {
    model: quantized_qwen3::ModelWeights,
    tokenizer: Tokenizer,
    device: Device,
}

impl Loaded {
    /// Loads the GGUF model and its `tokenizer.json` on `device`.
    ///
    /// # Errors
    /// The files cannot be read, or candle cannot build the model from them.
    pub fn load(gguf: &Path, tokenizer: &Path, device: &Device) -> Result<Self, RouterError> {
        let mut file = File::open(gguf).context(OpenSnafu { path: gguf })?;
        let content = gguf_file::Content::read(&mut file).context(CandleSnafu)?;
        let model = quantized_qwen3::ModelWeights::from_gguf(content, &mut file, device).context(CandleSnafu)?;
        let tokenizer =
            Tokenizer::from_file(tokenizer).map_err(|e| TokenizerSnafu { message: e.to_string() }.build())?;
        Ok(Self { model, tokenizer, device: device.clone() })
    }

    /// Ids of `text`: special tokens written in the text are read as such, none is added.
    ///
    /// # Errors
    /// The tokenizer cannot encode `text`.
    pub fn encode(&self, text: &str) -> Result<Vec<u32>, RouterError> {
        let encoding =
            self.tokenizer.encode(text, false).map_err(|e| TokenizerSnafu { message: e.to_string() }.build())?;
        Ok(encoding.get_ids().to_vec())
    }

    /// Id of the first token of `word`, as it starts an answer.
    ///
    /// # Errors
    /// The tokenizer cannot encode `word`, or it gives no token.
    pub fn first_token(&self, word: &str) -> Result<u32, RouterError> {
        Ok(self.encode(word)?.first().copied().context(TokenizerSnafu { message: format!("no token for {word:?}") })?)
    }

    /// Logits of the token that follows `prompt`: one prefill, last position. The KV cache starts
    /// empty on every call.
    ///
    /// # Errors
    /// The prompt cannot be encoded or the forward pass fails.
    pub fn next_token_logits(&mut self, prompt: &str) -> Result<Vec<f32>, RouterError> {
        let ids = self.encode(prompt)?;
        let input = Tensor::new(ids.as_slice(), &self.device).and_then(|t| t.unsqueeze(0)).context(CandleSnafu)?;
        self.model.clear_kv_cache();
        let logits = self.model.forward(&input, 0).context(CandleSnafu)?;
        Ok(logits
            .squeeze(0)
            .and_then(|t| t.to_dtype(DType::F32))
            .and_then(|t| t.to_vec1::<f32>())
            .context(CandleSnafu)?)
    }
}

#[cfg(test)]
#[path = "arch_tests.rs"]
mod arch_tests;
