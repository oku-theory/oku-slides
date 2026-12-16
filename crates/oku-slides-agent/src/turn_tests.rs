use oku_slides_i18n::Localizer;
use speculoos::prelude::*;

use agent_client_protocol::schema::v1::ContentBlock;
use oku_slides_platform::storage::Storage;
use oku_slides_session::DocumentKind;

use super::{first_turn_blocks, permission_note};
use crate::instructions::InstructionSource;

#[test]
fn permission_note_without_received_guides_is_none() {
    assert_that!(permission_note(&[], &Localizer::new(Some("en")))).is_none();
}

#[test]
fn permission_note_names_the_received_guides() {
    let names = ["Acme".to_owned(), "Beta".to_owned()];
    let note = permission_note(&names, &Localizer::new(Some("en")));
    assert_that!(note.as_deref().unwrap_or_default()).contains("received guide of");
    assert_that!(note.as_deref().unwrap_or_default()).contains("Acme, Beta");
}

#[test]
fn permission_note_is_translated() {
    let names = ["Acme".to_owned()];
    let fr = permission_note(&names, &Localizer::new(Some("fr")));
    let en = permission_note(&names, &Localizer::new(Some("en")));
    assert_that!(fr.clone()).is_not_equal_to(en);
    assert_that!(fr.unwrap_or_default()).contains("Acme");
}

fn texts(blocks: &[ContentBlock]) -> Vec<String> {
    blocks
        .iter()
        .map(|b| match b {
            ContentBlock::Text(t) => t.text.clone(),
            other => panic!("not a text block: {other:?}"),
        })
        .collect()
}

/// The first turn of a deck tab sends the overridden core, paragraph, widget and design texts in that order (t-1867).
#[test]
fn first_turn_blocks_send_the_override_files() {
    let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("temp dir: {e}"));
    for (name, text) in [
        ("agent.md", "Core."),
        ("deck.md", "Deck."),
        ("knowledge.md", "Knowledge."),
        ("widgets.md", "Widgets."),
        ("design.md", "Design."),
    ] {
        std::fs::write(dir.path().join(name), text).unwrap_or_else(|e| panic!("write: {e}"));
    }
    let storage = Storage::local().unwrap_or_else(|e| panic!("storage: {e}"));
    let loaded = InstructionSource::Files { storage, dir: dir.path().to_owned() }.load();
    let blocks = first_turn_blocks(&loaded, DocumentKind::Deck).unwrap_or_else(|e| panic!("blocks: {e}"));
    assert_that!(texts(&blocks))
        .is_equal_to(["Core.", "Deck.\n\nKnowledge.", "Widgets.", "Design."].map(str::to_owned).to_vec());
}

#[test]
fn add_usage_two_replies_are_summed() {
    use agent_client_protocol::schema::v1::Usage;
    let a = Usage::new(10, 6, 4).cached_read_tokens(3);
    let b = Usage::new(5, 2, 3);
    let sum = super::add_usage(Some(a), Some(b)).unwrap();
    assert_that!((sum.total_tokens, sum.input_tokens, sum.output_tokens)).is_equal_to((15, 8, 7));
    assert_that!(sum.cached_read_tokens).is_equal_to(Some(3));
    assert_that!(sum.thought_tokens).is_none();
}

#[test]
fn add_usage_one_missing_keeps_the_other() {
    use agent_client_protocol::schema::v1::Usage;
    assert_that!(super::add_usage(None, Some(Usage::new(1, 1, 0))).map(|u| u.total_tokens)).is_equal_to(Some(1));
    assert_that!(super::add_usage(None, None)).is_none();
}

#[test]
fn fulfilment_checking_key_in_en_and_fr() {
    let key = "agent-fulfilment-checking";
    assert_that!(Localizer::new(Some("en")).tr(key)).is_equal_to("Checking the request…".to_owned());
    assert_that!(Localizer::new(Some("fr")).tr(key)).is_equal_to("Vérification de la demande…".to_owned());
}
