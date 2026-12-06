use speculoos::prelude::*;

use super::*;

#[test]
fn chat_prompt_opens_the_assistant_turn_with_the_prefix_after_an_empty_think_block() {
    let prompt = chat_prompt("hi", "Route:");
    assert_that!(&prompt.ends_with("<|im_start|>assistant\n<think>\n\n</think>\n\nRoute:")).is_true();
}

#[test]
fn chat_prompt_carries_the_user_text() {
    assert_that!(&chat_prompt("bonjour", "").starts_with("<|im_start|>user\nbonjour<|im_end|>")).is_true();
}

#[test]
fn a_missing_model_file_is_an_open_error() {
    let missing = std::path::Path::new("/nonexistent/model.gguf");
    let err = Loaded::load(missing, missing, &Device::Cpu).err().map(|e| e.to_string());
    assert_that!(&err).is_equal_to(Some("cannot open /nonexistent/model.gguf".to_owned()));
}
