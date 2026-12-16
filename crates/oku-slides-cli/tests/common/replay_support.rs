//! Replay tests' tooling: the fake agent's data folder, the smoke scenario, `replay run` and pack variants.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::Value;
use speculoos::prelude::*;

use crate::common::{Workdir, oku_slides, workdir};

pub const IGNORED: &str = "needs OKU_FAKE_AGENT, run by just replay-smoke";

pub fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

pub fn fonts() -> PathBuf {
    repo().join("assets/fonts")
}

/// A fresh data folder whose `config.toml` offers the fake agent (preset `fake`) on `script`.
pub struct Setup {
    pub dir: Workdir,
}

pub fn setup(name: &str, script: &str) -> Setup {
    let fake = std::env::var("OKU_FAKE_AGENT").unwrap_or_else(|_| panic!("OKU_FAKE_AGENT is unset: {IGNORED}"));
    let dir = workdir(name);
    let log = dir.join("fake-agent.log");
    let smoke = repo().join("fixtures/replay/smoke");
    let script = smoke.join(script);
    let bis = smoke.join("fake-agent-bis.json");
    let config = format!(
        "[agent]\nsimple = \"fake\"\ncomplex = \"fake\"\n\n[agent.presets.fake]\nname = \"Fake\"\ncommand = {fake:?}\nargs = [\"--script\", {:?}, \"--log\", {:?}]\n\n\
         [agent.presets.fake-bis]\nname = \"Fake bis\"\ncommand = {fake:?}\nargs = [\"--script\", {:?}, \"--log\", {:?}]\n\n\
         [agent.presets.fake-confined]\nname = \"Fake confined\"\ncommand = {fake:?}\nargs = [\"--script\", {:?}, \"--log\", {:?}]\nconfine = \"claude_code\"\n\n\
         [agent.presets.fake-broken]\nname = \"Fake broken\"\ncommand = \"/nonexistent/oku-no-such-agent\"\nargs = []\n",
        script.display().to_string(),
        log.display().to_string(),
        bis.display().to_string(),
        dir.join("fake-agent-bis.log").display().to_string(),
        script.display().to_string(),
        dir.join("fake-agent-confined.log").display().to_string()
    );
    fs::create_dir_all(dir.join("data")).unwrap_or_else(|e| panic!("data: {e}"));
    fs::write(dir.join("data/config.toml"), config).unwrap_or_else(|e| panic!("config: {e}"));
    Setup { dir }
}

/// The smoke scenario folder copied to `<dir>/scn`, its `scenario.toml` replaced by `body` if given.
pub fn scenario(dir: &Path, body: Option<&str>) -> PathBuf {
    let from = repo().join("fixtures/replay/smoke");
    let to = dir.join("scn");
    fs::create_dir_all(to.join("renders")).unwrap_or_else(|e| panic!("scn: {e}"));
    for file in ["scenario.toml", "logo.png", "renders/s01.png"] {
        fs::copy(from.join(file), to.join(file)).unwrap_or_else(|e| panic!("copy {file}: {e}"));
    }
    if let Some(body) = body {
        fs::write(to.join("scenario.toml"), body).unwrap_or_else(|e| panic!("scenario: {e}"));
    }
    to.join("scenario.toml")
}

pub fn command(s: &Setup) -> Command {
    let mut cmd = oku_slides(&s.dir, "en");
    cmd.env("OKU_SLIDES_PATHS__DECKS", s.dir.join("decks")).arg("--fonts").arg(fonts()).args(["replay", "run"]);
    cmd
}

/// `replay run` with `args`, not judged.
pub fn replay(s: &Setup, args: &[&str]) -> Output {
    replay_judged(s, &[args, &["--no-judge"]].concat())
}

/// `replay run` with `args`, judged by the judge they name.
pub fn replay_judged(s: &Setup, args: &[&str]) -> Output {
    command(s).args(args).output().unwrap_or_else(|e| panic!("replay: {e}"))
}

pub fn arg(path: &Path) -> &str {
    path.to_str().unwrap_or_else(|| panic!("non UTF-8 path {}", path.display()))
}

/// The one agent folder of the one run under `out`: `<out>/<timestamp>/fake`.
pub fn agent_dir(out: &Path) -> PathBuf {
    let runs: Vec<PathBuf> = fs::read_dir(out)
        .unwrap_or_else(|e| panic!("{}: {e}", out.display()))
        .map(|e| e.unwrap_or_else(|e| panic!("entry: {e}")).path())
        .collect();
    assert_that!(runs).has_length(1);
    runs[0].join("fake")
}

pub fn json(path: &Path) -> Value {
    let text = fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}
