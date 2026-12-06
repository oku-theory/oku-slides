use oku_slides_i18n::Localizer;
use oku_slides_platform::config::{AgentPreset, Target};
use oku_slides_session::{Platform, Settings};
use speculoos::prelude::*;

use super::AgentChoice;
use crate::{Launch, Link};

fn choice(platform: &Platform) -> AgentChoice {
    let launch = Launch {
        command: String::new(),
        args: Vec::new(),
        path: None,
        process_dir: platform.settings.paths.data().join(crate::config::AGENT_PROCESS_DIR),
        ready_within: std::time::Duration::from_secs(1),
    };
    AgentChoice::new(platform, Link::new(launch, platform.storage.clone()))
}

fn fr() -> Localizer {
    Localizer::new(Some("fr"))
}

/// A platform whose active agent runs the bare command `agent-acp`, looked up on `path`.
fn bare_command_platform(data: &std::path::Path, path: Option<std::ffi::OsString>) -> Platform {
    let mut settings = Settings::defaults().unwrap_or_else(|e| panic!("settings: {e}"));
    settings.paths.data = Some(data.to_path_buf());
    settings.paths.decks = Some(data.join("decks"));
    settings
        .agent
        .insert_preset("bare", AgentPreset::new("Bare", "agent-acp", Vec::new()))
        .unwrap_or_else(|e| panic!("preset: {e}"));
    settings
        .agent
        .set_targets(Target::new("bare", None), Target::new("bare", None))
        .unwrap_or_else(|e| panic!("agent: {e}"));
    settings.i18n.locale = Some("fr".into());
    let mut platform = Platform::with_settings(settings).unwrap_or_else(|e| panic!("platform: {e}"));
    platform.program_path = oku_slides_platform::ProgramPath::fixed(path);
    platform
}

#[test]
fn availability_finds_a_bare_command_on_the_program_path() {
    let dir = tempfile::tempdir().unwrap();
    let bin = dir.path().join("bin");
    std::fs::create_dir_all(&bin).unwrap();
    std::fs::write(bin.join("agent-acp"), b"#!/bin/sh\n").unwrap();
    let platform = bare_command_platform(dir.path(), Some(bin.into_os_string()));
    assert_that!(choice(&platform).availability()).is_none();
}

#[test]
fn availability_of_a_command_off_the_program_path_says_where_to_fix_it() {
    let dir = tempfile::tempdir().unwrap();
    let platform = bare_command_platform(dir.path(), Some(dir.path().as_os_str().to_owned()));
    let expected = fr().tr_with("agent-not-found", &[("command", "agent-acp".into())]);
    assert_that!(choice(&platform).availability()).is_equal_to(Some(expected));
    assert_that!(fr().tr("agent-not-found")).contains("PATH");
}

#[test]
fn launch_of_carries_the_program_path() {
    let dir = tempfile::tempdir().unwrap();
    let platform = bare_command_platform(dir.path(), Some("/login/bin".into()));
    let launch = AgentChoice::launch_of(&AgentPreset::new("Bare", "agent-acp", Vec::new()), &platform);
    let path = launch.path.as_ref().and_then(|p| p.get()).map(std::ffi::OsStr::to_owned);
    assert_that!(path).is_equal_to(Some("/login/bin".into()));
}

#[test]
fn launch_of_runs_the_agent_in_the_agent_process_dir() {
    let dir = tempfile::tempdir().unwrap();
    let platform = bare_command_platform(dir.path(), None);
    let launch = AgentChoice::launch_of(&AgentPreset::new("Bare", "agent-acp", Vec::new()), &platform);
    assert_that!(launch.process_dir).is_equal_to(platform.settings.paths.data().join("agent-process"));
}

#[test]
fn diagnosis_names_the_complex_agent() {
    let dir = tempfile::tempdir().unwrap();
    let platform = bare_command_platform(dir.path(), Some(dir.path().as_os_str().to_owned()));
    let d = choice(&platform).diagnosis();
    assert_that!((d.preset, d.name)).is_equal_to(("bare".to_owned(), "Bare".to_owned()));
}
