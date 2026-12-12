use std::fs;
use std::path::Path;

use oku_slides_i18n::{Localize, Localizer, available};
use oku_slides_platform::storage::Storage;
use oku_slides_replay::{NotResumable, ReplayError, ReplayErrorKind, Scenario, SetupField};
use speculoos::prelude::*;

use super::*;

#[test]
fn errors_every_kind_has_a_key_in_every_locale() {
    let keys: Vec<String> = ReplayErrorKind::ALL
        .iter()
        .map(|k| replay_key(*k))
        .chain(ReplayCliErrorKind::ALL.iter().filter_map(|k| cli_key(*k)))
        .collect();
    assert_that!(keys.len()).is_equal_to(ReplayErrorKind::ALL.len() + ReplayCliErrorKind::ALL.len() - 2);
    for locale in available() {
        let l = Localizer::new(Some(locale));
        let missing: Vec<&String> = keys.iter().filter(|k| !l.has(k)).collect();
        assert_that!(missing).named(locale).is_empty();
    }
}

#[test]
fn errors_missing_file_renders_in_fr() {
    let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("tempdir: {e}"));
    let path = dir.path().join("scenario.toml");
    fs::write(&path, "name = \"s\"\n[[steps]]\nid = 4\nprompt = \"p\"\nattachments = [\"gone.png\"]\n")
        .unwrap_or_else(|e| panic!("write: {e}"));
    let storage = Storage::local().unwrap_or_else(|e| panic!("storage: {e}"));
    let err = Scenario::load(&storage, &path).map(|_| ()).map_err(ReplayCliError::from);
    let err = err.err().unwrap_or_else(|| panic!("loaded a scenario with a missing file"));
    assert_that!(err.kind()).is_equal_to(ReplayCliErrorKind::Replay);
    let fr = err.localize(&Localizer::new(Some("fr")));
    let en = err.localize(&Localizer::new(Some("en")));
    assert_that!(fr).contains("gone.png");
    assert_that!(fr).contains("4");
    assert_that!(fr).is_not_equal_to(en);
}

#[test]
fn errors_missing_checkpoint_renders_in_de() {
    let err = ReplayCliError::missing_checkpoint(2, std::path::Path::new("/r/step-002/deck.oku-slides.pdf"));
    assert_that!(err.kind()).is_equal_to(ReplayCliErrorKind::MissingCheckpoint);
    let de = err.localize(&Localizer::new(Some("de")));
    assert_that!(de).contains("step-002");
    assert_that!(de).is_not_equal_to(err.localize(&Localizer::new(Some("en"))));
}

#[test]
fn errors_child_timeout_renders_in_ja() {
    let err: ReplayCliError = ChildTimeoutSnafu { seconds: 300_u64 }.build().into();
    assert_that!(err.kind()).is_equal_to(ReplayCliErrorKind::ChildTimeout);
    let ja = err.localize(&Localizer::new(Some("ja")));
    assert_that!(ja).contains("300");
    assert_that!(ja).is_not_equal_to(err.localize(&Localizer::new(Some("en"))));
}

#[test]
fn errors_judge_timeout_renders_in_es() {
    let err = ReplayCliError::from(oku_slides_replay::ReplayError::judge_timeout(42));
    assert_that!(err.kind()).is_equal_to(ReplayCliErrorKind::Replay);
    let es = err.localize(&Localizer::new(Some("es")));
    assert_that!(es).contains("42");
    assert_that!(es).is_not_equal_to(err.localize(&Localizer::new(Some("en"))));
}

#[test]
fn errors_compare_too_few_renders_in_ja() {
    let err = ReplayCliError::from(oku_slides_replay::ReplayError::compare_too_few());
    let ja = err.localize(&Localizer::new(Some("ja")));
    assert_that!(ja).is_not_equal_to(err.localize(&Localizer::new(Some("en"))));
}

#[test]
fn errors_compare_mismatch_renders_the_field_in_de() {
    let err = ReplayCliError::from(oku_slides_replay::ReplayError::compare_mismatch("rubric"));
    let de = err.localize(&Localizer::new(Some("de")));
    assert_that!(de).contains("rubric");
    assert_that!(de).is_not_equal_to(err.localize(&Localizer::new(Some("en"))));
}

#[test]
fn errors_compare_messages_exist_in_every_locale() {
    let keys = [
        "cli-cmd-replay-compare",
        "cli-arg-replay-compare-runs",
        "cli-arg-replay-compare-out",
        "cli-replay-compare-row",
        "cli-replay-compared",
    ];
    for locale in available() {
        let l = Localizer::new(Some(locale));
        let missing: Vec<&str> = keys.iter().copied().filter(|k| !l.has(k)).collect();
        assert_that!(missing).named(locale).is_empty();
    }
}

#[test]
fn errors_duplicate_agent_renders_the_agent_in_fr() {
    let err: ReplayCliError = DuplicateAgentSnafu { agent: "codex-o3" }.build().into();
    assert_that!(err.kind()).is_equal_to(ReplayCliErrorKind::DuplicateAgent);
    let fr = err.localize(&Localizer::new(Some("fr")));
    assert_that!(fr).contains("codex-o3");
    assert_that!(fr).is_not_equal_to(err.localize(&Localizer::new(Some("en"))));
}

#[test]
fn errors_pack_update_refused_renders_the_reason_in_fr() {
    let err: ReplayCliError = PackUpdateRefusedSnafu { message: "raison" }.build().into();
    assert_that!(err.kind()).is_equal_to(ReplayCliErrorKind::PackUpdateRefused);
    let fr = err.localize(&Localizer::new(Some("fr")));
    assert_that!(fr).contains("raison");
    assert_that!(fr).is_not_equal_to(err.localize(&Localizer::new(Some("en"))));
}

#[test]
fn errors_agents_failed_renders_the_agents_in_fr() {
    let err: ReplayCliError = AgentsFailedSnafu { agents: "a, b" }.build().into();
    assert_that!(err.kind()).is_equal_to(ReplayCliErrorKind::AgentsFailed);
    let fr = err.localize(&Localizer::new(Some("fr")));
    assert_that!(fr).contains("a, b");
    assert_that!(fr).is_not_equal_to(err.localize(&Localizer::new(Some("en"))));
}

#[test]
fn errors_agent_failed_line_exists_in_every_locale() {
    for locale in available() {
        let l = Localizer::new(Some(locale));
        assert_that!(l.has("cli-replay-agent-failed")).named(locale).is_true();
    }
}

#[test]
fn errors_train_not_resumable_renders_the_reason_in_fr() {
    let err = ReplayError::train_not_resumable(NotResumable::SetupDiffers(SetupField::Judge));
    assert_that!(replay_key(err.kind()).as_str()).is_equal_to("cli-replay-error-train-not-resumable");
    let fr = localize_replay(&err, &Localizer::new(Some("fr")));
    assert_that!(fr.as_str())
        .is_equal_to("L'entraînement ne peut pas reprendre : le juge diffère de celui de l'entraînement");
    let note = ReplayError::train_not_resumable(NotResumable::note_missing(Path::new("/t/iteration-01.md")));
    assert_that!(localize_replay(&note, &Localizer::new(Some("fr"))).as_str()).contains("/t/iteration-01.md");
}

#[test]
fn errors_train_not_resumable_names_the_pin_policy_it_needs() {
    let frozen = ReplayError::train_not_resumable(NotResumable::SetupDiffers(SetupField::PinsFrozen));
    let adopted = ReplayError::train_not_resumable(NotResumable::SetupDiffers(SetupField::PinsAdopted));
    assert_that!(localize_replay(&frozen, &Localizer::new(Some("en"))).as_str()).contains("froze its pins");
    assert_that!(localize_replay(&frozen, &Localizer::new(Some("fr"))).as_str()).is_equal_to(
        "L'entraînement ne peut pas reprendre : l'entraînement a figé ses pins : reprenez-le avec --keep-pins",
    );
    assert_that!(localize_replay(&adopted, &Localizer::new(Some("fr"))).as_str()).contains("sans --keep-pins");
}

#[test]
fn errors_training_kinds_render_their_fields_in_fr() {
    let cases: Vec<(ReplayCliError, ReplayCliErrorKind, &str)> = vec![
        (
            GuardTooManyFilesSnafu { root: "/r", limit: 7_usize }.build().into(),
            ReplayCliErrorKind::GuardTooManyFiles,
            "/r",
        ),
        (JudgeSamplesTooFewSnafu { samples: 1_u8 }.build().into(), ReplayCliErrorKind::JudgeSamplesTooFew, "1"),
        (BaseStepFailedSnafu { step: 4_u32, path: "/b" }.build().into(), ReplayCliErrorKind::BaseStepFailed, "/b"),
        (
            BadOptimizerCommandSnafu { text: "a 'b", message: "quote" }.build().into(),
            ReplayCliErrorKind::BadOptimizerCommand,
            "a 'b",
        ),
        (OptimizerNotFoundSnafu { program: "opt" }.build().into(), ReplayCliErrorKind::OptimizerNotFound, "opt"),
    ];
    for (err, kind, field) in cases {
        assert_that!(err.kind()).is_equal_to(kind);
        let fr = err.localize(&Localizer::new(Some("fr")));
        assert_that!(fr).contains(field);
        assert_that!(fr).is_not_equal_to(err.localize(&Localizer::new(Some("en"))));
    }
}

#[test]
fn errors_into_replay_keeps_the_library_error_and_wraps_the_rest() {
    let own = ReplayCliError::from(oku_slides_replay::ReplayError::judge_timeout(3)).into_replay();
    assert_that!(own.kind()).is_equal_to(ReplayErrorKind::JudgeTimeout);
    let other: ReplayCliError = OptimizerNotFoundSnafu { program: "opt" }.build().into();
    assert_that!(other.into_replay().kind()).is_equal_to(ReplayErrorKind::OptimizerFailed);
}
