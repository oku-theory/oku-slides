//! `oku-slides replay run` against the fake ACP agent (`just replay-smoke` sets `OKU_FAKE_AGENT`).
#![expect(clippy::panic, reason = "test helpers fail the test with a message")]
// The judge tests run `fixtures/replay/fake-judge.sh`, `hang.sh` and `dying-judge.sh` as the judge command.

mod common;

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::time::{Duration, Instant};

use oku_slides_core::PackKind;
use oku_slides_platform::storage::Storage;
use oku_slides_replay::{validate_variant, variant_hash};
use oku_slides_session::PackManifest;
use serde_json::Value;
use sha2::{Digest, Sha256};
use speculoos::prelude::*;
use uuid::Uuid;

use common::{Workdir, assert_success, describe, oku_slides, workdir};

const IGNORED: &str = "needs OKU_FAKE_AGENT, run by just replay-smoke";

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn fonts() -> PathBuf {
    repo().join("assets/fonts")
}

/// A fresh data folder whose `config.toml` offers the fake agent (preset `fake`) on `script`.
struct Setup {
    dir: Workdir,
    log: PathBuf,
}

fn setup(name: &str, script: &str) -> Setup {
    let fake = std::env::var("OKU_FAKE_AGENT").unwrap_or_else(|_| panic!("OKU_FAKE_AGENT is unset: {IGNORED}"));
    let dir = workdir(name);
    let log = dir.join("fake-agent.log");
    let smoke = repo().join("fixtures/replay/smoke");
    let script = smoke.join(script);
    let bis = smoke.join("fake-agent-bis.json");
    let config = format!(
        "[agent]\nsimple = \"fake\"\ncomplex = \"fake\"\n\n[agent.presets.fake]\nname = \"Fake\"\ncommand = {fake:?}\nargs = [\"--script\", {:?}, \"--log\", {:?}]\n\n\
         [agent.presets.fake-bis]\nname = \"Fake bis\"\ncommand = {fake:?}\nargs = [\"--script\", {:?}, \"--log\", {:?}]\n\n\
         [agent.presets.fake-broken]\nname = \"Fake broken\"\ncommand = \"/nonexistent/oku-no-such-agent\"\nargs = []\n",
        script.display().to_string(),
        log.display().to_string(),
        bis.display().to_string(),
        dir.join("fake-agent-bis.log").display().to_string()
    );
    fs::create_dir_all(dir.join("data")).unwrap_or_else(|e| panic!("data: {e}"));
    fs::write(dir.join("data/config.toml"), config).unwrap_or_else(|e| panic!("config: {e}"));
    Setup { dir, log }
}

/// The smoke scenario folder copied to `<dir>/scn`, its `scenario.toml` replaced by `body` if given.
fn scenario(dir: &Path, body: Option<&str>) -> PathBuf {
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

fn command(s: &Setup) -> Command {
    let mut cmd = oku_slides(&s.dir, "en");
    cmd.env("OKU_SLIDES_PATHS__DECKS", s.dir.join("decks")).arg("--fonts").arg(fonts()).args(["replay", "run"]);
    cmd
}

/// `replay run` with `args`, not judged.
fn replay(s: &Setup, args: &[&str]) -> Output {
    replay_judged(s, &[args, &["--no-judge"]].concat())
}

/// `replay run` with `args`, judged by the judge they name.
fn replay_judged(s: &Setup, args: &[&str]) -> Output {
    command(s).args(args).output().unwrap_or_else(|e| panic!("replay: {e}"))
}

fn fixture(name: &str) -> PathBuf {
    repo().join("fixtures/replay").join(name)
}

fn arg(path: &Path) -> &str {
    path.to_str().unwrap_or_else(|| panic!("non UTF-8 path {}", path.display()))
}

/// The one agent folder of the one run under `out`: `<out>/<timestamp>/fake`.
fn agent_dir(out: &Path) -> PathBuf {
    let runs: Vec<PathBuf> = fs::read_dir(out)
        .unwrap_or_else(|e| panic!("{}: {e}", out.display()))
        .map(|e| e.unwrap_or_else(|e| panic!("entry: {e}")).path())
        .collect();
    assert_that!(runs).has_length(1);
    runs[0].join("fake")
}

fn json(path: &Path) -> Value {
    let text = fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn log(s: &Setup) -> String {
    fs::read_to_string(&s.log).unwrap_or_else(|e| panic!("fake agent log: {e}"))
}

fn png_size(path: &Path) -> (u32, u32) {
    let bytes = fs::read(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let be = |at: usize| u32::from_be_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]]);
    (be(16), be(20))
}

fn git_status() -> String {
    let out = Command::new("git")
        .arg("-C")
        .arg(repo())
        .args(["status", "--porcelain"])
        .output()
        .unwrap_or_else(|e| panic!("git: {e}"));
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn shot<'a>(step: &'a Value, slide: &str) -> &'a Value {
    step["shots"]
        .as_array()
        .and_then(|shots| shots.iter().find(|s| s["slide"] == slide))
        .unwrap_or_else(|| panic!("no shot of {slide} in {step}"))
}

/// A one-step scenario: prompt `first`.
const ONE_STEP: &str = "name = \"one\"\n\n[[steps]]\nid = 1\nprompt = \"first\"\n";

const TWO_STEPS: &str =
    "name = \"two\"\n\n[[steps]]\nid = 1\nprompt = \"first\"\n\n[[steps]]\nid = 2\nprompt = \"second\"\n";

#[test]
#[ignore = "needs OKU_FAKE_AGENT, run by just replay-smoke"]
fn replay_smoke_writes_pngs_checkpoint_and_answers() {
    let s = setup("replay-smoke", "fake-agent.json");
    let scn = scenario(&s.dir, None);
    let before = git_status();
    let out = replay(&s, &[arg(&scn)]);
    assert_success("replay run", &out, &[]);
    let run = agent_dir(&s.dir.join("scn/runs"));

    let step1 = json(&run.join("step-001/step.json"));
    let title = shot(&step1, "s-title");
    assert_that!(title["changed"]).is_equal_to(Value::Bool(true));
    let file = title["file"].as_str().unwrap_or_else(|| panic!("file in {title}"));
    assert_that!(png_size(&run.join(file))).is_equal_to((960, 540));
    // The fresh deck's slides and the new one are all new: one PNG each, nothing else.
    let shots = step1["shots"].as_array().unwrap_or_else(|| panic!("shots in {step1}"));
    assert_that!(shots.iter().all(|s| s["changed"] == Value::Bool(true))).is_true();
    let slides = fs::read_dir(run.join("step-001/slides")).unwrap_or_else(|e| panic!("slides: {e}"));
    let pngs: Vec<_> = slides.flatten().map(|e| e.file_name()).collect();
    assert_that!(pngs.iter().all(|n| Path::new(n).extension().is_some_and(|x| x == "png"))).is_true();
    assert_that!(pngs.len()).is_equal_to(shots.len());
    assert_that!(step1["cost_usd"].is_f64()).is_true();
    assert_that!(run.join("step-001/deck.oku-slides.pdf").is_file()).is_true();

    let answers = json(&run.join("step-002/answers.json"));
    let answers = answers.as_array().unwrap_or_else(|| panic!("answers: {answers}"));
    assert_that!(answers).has_length(1);
    assert_that!(answers[0]["action"]).is_equal_to(Value::from("choose"));
    assert_that!(answers[0]["flagged"]).is_equal_to(Value::Bool(false));
    let step2 = json(&run.join("step-002/step.json"));
    assert_that!(shot(&step2, "s-title")["changed"]).is_equal_to(Value::Bool(false));
    assert_that!(run.join("step-002/deck.oku-slides.pdf").is_file()).is_true();

    let step3 = json(&run.join("step-003/step.json"));
    assert_that!(step3["substitutions"].as_array().map(Vec::len)).is_equal_to(Some(1));
    assert_that!(shot(&step3, "s-logo")["changed"]).is_equal_to(Value::Bool(true));
    let record = json(&run.join("run.json"));
    assert_that!(record["steps"].as_array().map(Vec::len)).is_equal_to(Some(3));
    assert_that!(record["meta"]["variant_sha256"]).is_equal_to(Value::Null);
    assert_that!(git_status()).is_equal_to(before);
}

/// A variant whose only pack is the widgets pack `id` (namespace `ns`), in the version whose parent
/// is `parent`; returns the variant folder and that version, hex.
fn pack_variant(dir: &Path, name: &str, id: Uuid, ns: &str, parent: Option<&str>) -> (PathBuf, String) {
    let created = if parent.is_some() { "2026-10-02T10:00:00Z" } else { "2026-10-01T10:00:00Z" };
    let manifest: PackManifest = serde_json::from_value(
        serde_json::json!({"id": id, "name": "Charte", "namespace": ns, "parent": parent, "created": created}),
    )
    .unwrap_or_else(|e| panic!("manifest: {e}"));
    let files = manifest.to_files(PackKind::Widgets, BTreeMap::new()).unwrap_or_else(|e| panic!("pack: {e}"));
    let variant = dir.join(name);
    fs::create_dir_all(variant.join("instructions")).unwrap_or_else(|e| panic!("variant: {e}"));
    fs::write(variant.join("instructions/design.md"), "Keep it short.\n").unwrap_or_else(|e| panic!("design.md: {e}"));
    let pack = variant.join("packs/charte");
    fs::create_dir_all(pack.join("widgets")).unwrap_or_else(|e| panic!("pack dir: {e}"));
    let json = files.pack_json().unwrap_or_else(|e| panic!("pack json: {e}"));
    fs::write(pack.join("widgets.json"), json).unwrap_or_else(|e| panic!("widgets.json: {e}"));
    (variant, files.version().to_string())
}

#[test]
#[ignore = "needs OKU_FAKE_AGENT, run by just replay-smoke"]
fn replay_update_packs_moves_the_checkpoint_pins_and_compare_refuses_the_mix() {
    let s = setup("replay-update-packs", "fake-agent-packs.json");
    let (id, ns) = (Uuid::new_v4(), "charte");
    let (old, v0) = pack_variant(&s.dir, "old", id, ns, None);
    let (new, v1) = pack_variant(&s.dir, "new", id, ns, Some(&v0));
    let body =
        format!("name = \"packs\"\n\n[[steps]]\nid = 1\nprompt = \"pin {ns}\"\n\n[[steps]]\nid = 2\nprompt = \"b\"\n");
    let scn = scenario(&s.dir, Some(&body));
    let first_out = s.dir.join("first");
    let first = replay(&s, &[arg(&scn), "--steps", "1", "--variant", arg(&old), "--out", arg(&first_out)]);
    assert_success("base run", &first, &[]);
    let base = agent_dir(&first_out);
    let resumed = |out: &Path, update: bool| {
        let mut args = vec![arg(&scn), "--from", "2", "--base", arg(&base), "--variant", arg(&new), "--out", arg(out)];
        if update {
            args.push("--update-packs");
        }
        let run = replay(&s, &args);
        assert_success("resumed run", &run, &[("base run", &first)]);
        (run, agent_dir(out))
    };
    let (updated, updated_dir) = resumed(&s.dir.join("updated"), true);
    let (_, pinned_dir) = resumed(&s.dir.join("pinned"), false);

    let meta = json(&updated_dir.join("run.json"))["meta"].clone();
    assert_that!(meta["packs_updated"]).is_equal_to(Value::Bool(true));
    let moved = serde_json::json!([{"pin": "widgets", "namespace": ns, "from": v0, "to": v1}]);
    assert_that!(meta["adopted"]).is_equal_to(moved);
    assert_that!(String::from_utf8_lossy(&updated.stdout).into_owned()).contains("pins moved: 1");
    let control = json(&pinned_dir.join("run.json"))["meta"].clone();
    assert_that!((control["packs_updated"].clone(), control.get("adopted").cloned()))
        .is_equal_to((Value::Bool(false), None));

    let compared = oku_slides(&s.dir, "en")
        .args(["replay", "compare", arg(&updated_dir), arg(&pinned_dir)])
        .output()
        .unwrap_or_else(|e| panic!("compare: {e}"));
    assert_that!(compared.status.success()).is_false();
    assert_that!(String::from_utf8_lossy(&compared.stderr).into_owned()).contains("packs_updated");
}

#[test]
#[ignore = "needs OKU_FAKE_AGENT, run by just replay-smoke"]
fn replay_with_variant_records_its_hash() {
    let s = setup("replay-variant", "fake-agent.json");
    let scn = scenario(&s.dir, Some(TWO_STEPS));
    let variant = s.dir.join("variant");
    fs::create_dir_all(variant.join("instructions")).unwrap_or_else(|e| panic!("variant: {e}"));
    fs::write(variant.join("instructions/design.md"), "Prefer split panels.\n")
        .unwrap_or_else(|e| panic!("design.md: {e}"));
    let out = replay(&s, &[arg(&scn), "--variant", arg(&variant)]);
    assert_success("replay run --variant", &out, &[]);
    let storage = Storage::local().unwrap_or_else(|e| panic!("storage: {e}"));
    let files = validate_variant(&variant, &storage).unwrap_or_else(|e| panic!("variant: {e}"));
    let record = json(&agent_dir(&s.dir.join("scn/runs")).join("run.json"));
    assert_that!(record["meta"]["variant_sha256"]).is_equal_to(Value::from(variant_hash(&files)));
}

#[test]
#[ignore = "needs OKU_FAKE_AGENT, run by just replay-smoke"]
fn replay_step_one_attachment_reaches_the_prompt() {
    let s = setup("replay-attach", "fake-agent.json");
    let scn = scenario(&s.dir, None);
    let out = replay(&s, &[arg(&scn), "--steps", "1"]);
    assert_success("replay run", &out, &[]);
    let prompt = log(&s)
        .lines()
        .find(|l| l.contains("session/prompt"))
        .map_or_else(|| panic!("no prompt in the fake agent log"), str::to_owned);
    assert_that!(prompt).contains("\"image\"");
}

#[test]
#[ignore = "needs OKU_FAKE_AGENT, run by just replay-smoke"]
fn replay_step_timeout_cancels_and_stops() {
    let s = setup("replay-timeout", "fake-agent-hang.json");
    let scn = scenario(&s.dir, Some(TWO_STEPS));
    let out = replay(&s, &[arg(&scn), "--step-timeout-ms", "2000"]);
    assert!(!out.status.success(), "{}", describe("replay run", &out));
    let run = agent_dir(&s.dir.join("scn/runs"));
    let step1 = json(&run.join("step-001/step.json"));
    assert_that!(step1["error"]).is_equal_to(Value::from("timeout"));
    assert_that!(step1["stop"]).is_equal_to(Value::from("timeout"));
    assert_that!(log(&s)).contains("session/cancel");
    assert_that!(run.join("step-002").exists()).is_false();
}

#[test]
#[ignore = "needs OKU_FAKE_AGENT, run by just replay-smoke"]
fn replay_agent_error_ends_step_without_waiting() {
    let s = setup("replay-error", "fake-agent-error.json");
    let scn = scenario(&s.dir, Some(TWO_STEPS));
    let started = Instant::now();
    let out = replay(&s, &[arg(&scn)]);
    assert!(!out.status.success(), "{}", describe("replay run", &out));
    let run = agent_dir(&s.dir.join("scn/runs"));
    let step1 = json(&run.join("step-001/step.json"));
    let error = step1["error"].as_str().unwrap_or_else(|| panic!("no error in {step1}"));
    assert_that!(error).contains("refused");
    assert_that!(step1["duration_ms"].as_u64()).is_some().is_less_than(5_000);
    assert_that!(started.elapsed()).is_less_than(Duration::from_secs(120));
    assert_that!(log(&s).contains("session/cancel")).is_false();
}

#[test]
#[ignore = "needs OKU_FAKE_AGENT, run by just replay-smoke"]
fn replay_from_without_checkpoint_is_refused_before_launch() {
    let s = setup("replay-from-missing", "fake-agent.json");
    let scn = scenario(&s.dir, Some(TWO_STEPS));
    let base = s.dir.join("empty-run");
    fs::create_dir_all(&base).unwrap_or_else(|e| panic!("base: {e}"));
    let out = replay(&s, &[arg(&scn), "--from", "2", "--base", arg(&base)]);
    assert!(!out.status.success(), "{}", describe("replay run", &out));
    assert_that!(String::from_utf8_lossy(&out.stderr).into_owned()).contains("step-001");
    assert_that!(s.log.exists()).is_false();
}

#[test]
#[ignore = "needs OKU_FAKE_AGENT, run by just replay-smoke"]
fn replay_from_first_step_needs_no_base() {
    let s = setup("replay-from-first", "fake-agent.json");
    let scn = scenario(&s.dir, Some(ONE_STEP));
    let out = replay(&s, &[arg(&scn), "--from", "1"]);
    assert_success("replay run", &out, &[]);
    let record = json(&agent_dir(&s.dir.join("scn/runs")).join("run.json"));
    assert_that!(record["meta"]["base"]).is_equal_to(Value::Null);
    assert_that!(record["meta"]["start_step"]).is_equal_to(Value::from(1));
}

#[test]
#[ignore = "needs OKU_FAKE_AGENT, run by just replay-smoke"]
fn replay_from_resumes_on_checkpoint_before_gap() {
    let s = setup("replay-from-gap", "fake-agent.json");
    let body = "name = \"gap\"\n\n[[steps]]\nid = 1\nprompt = \"a\"\n\n[[steps]]\nid = 2\nprompt = \"b\"\n\n[[steps]]\nid = 5\nprompt = \"c\"\n";
    let scn = scenario(&s.dir, Some(body));
    let first_out = s.dir.join("first");
    let first = replay(&s, &[arg(&scn), "--steps", "1..2", "--out", arg(&first_out)]);
    assert_success("first run", &first, &[]);
    let base = agent_dir(&first_out);
    let second_out = s.dir.join("second");
    let second = replay(&s, &[arg(&scn), "--from", "5", "--base", arg(&base), "--out", arg(&second_out)]);
    assert_success("resumed run", &second, &[("first run", &first)]);

    let checkpoint = fs::read(base.join("step-002/deck.oku-slides.pdf")).unwrap_or_else(|e| panic!("checkpoint: {e}"));
    let sha = format!("{:x}", Sha256::digest(&checkpoint));
    let run = agent_dir(&second_out);
    let record = json(&run.join("run.json"));
    assert_that!(record["meta"]["base"]["checkpoint_sha256"]).is_equal_to(Value::from(sha));
    assert_that!(record["meta"]["start_step"]).is_equal_to(Value::from(5));
    let step5 = json(&run.join("step-005/step.json"));
    assert_that!(shot(&step5, "s-title")["changed"]).is_equal_to(Value::Bool(true));
}

#[test]
#[ignore = "needs OKU_FAKE_AGENT, run by just replay-smoke"]
fn replay_relative_paths_resolve_from_scenario_dir() {
    let s = setup("replay-relative", "fake-agent.json");
    scenario(&s.dir, None);
    let out = command(&s)
        .current_dir(&*s.dir)
        .args(["scn/scenario.toml", "--steps", "1", "--no-judge"])
        .output()
        .unwrap_or_else(|e| panic!("replay: {e}"));
    assert_success("replay run", &out, &[]);
    let run = agent_dir(&s.dir.join("scn/runs"));
    assert_that!(run.join("step-001/step.json").is_file()).is_true();
}

#[test]
#[ignore = "needs OKU_FAKE_AGENT, run by just replay-smoke"]
fn replay_skip_step_writes_checkpoint_and_continues() {
    let s = setup("replay-skip", "fake-agent.json");
    let body = "name = \"skip\"\n\n[[steps]]\nid = 1\nprompt = \"a\"\n\n[[steps]]\nid = 2\nprompt = \"b\"\nskip = true\n\n[[steps]]\nid = 3\nprompt = \"c\"\n";
    let scn = scenario(&s.dir, Some(body));
    let out = replay(&s, &[arg(&scn)]);
    assert_success("replay run", &out, &[]);
    let run = agent_dir(&s.dir.join("scn/runs"));
    let step2 = json(&run.join("step-002/step.json"));
    assert_that!(step2["skipped"]).is_equal_to(Value::Bool(true));
    assert_that!(run.join("step-002/deck.oku-slides.pdf").is_file()).is_true();
    assert_that!(run.join("step-003/step.json").is_file()).is_true();
}

/// The smoke scenario with its reference renders as the final reference.
fn judged_scenario(dir: &Path) -> PathBuf {
    let body = fs::read_to_string(repo().join("fixtures/replay/smoke/scenario.toml"))
        .unwrap_or_else(|e| panic!("smoke scenario: {e}"))
        .replacen("locale = \"en\"\n", "locale = \"en\"\nreference_dir = \"renders\"\n", 1);
    assert_that!(body.as_str()).contains("reference_dir");
    scenario(dir, Some(&body))
}

/// Checks the fake judge's scores landed: `judge.json` of judged steps, final pass, meta.
fn assert_fake_judged(run: &Path, judge: &Path) {
    let record = json(&run.join("run.json"));
    let steps = record["steps"].as_array().unwrap_or_else(|| panic!("steps in {record}"));
    let first = &steps[0];
    assert_that!(first["judged"]["status"]).is_equal_to(Value::from("verdict"));
    assert_that!(first["judged"]["headline"].as_f64()).is_some().is_greater_than(1.0);
    for step in steps {
        let file = run.join(format!("step-{:03}/judge.json", step["id"].as_u64().unwrap_or(0)));
        assert_that!(file.is_file()).is_equal_to(!step["judged"].is_null());
        if file.is_file() {
            assert_that!(json(&file)).is_equal_to(step["judged"].clone());
        }
    }
    assert_that!(record["final_judged"]["status"]).is_equal_to(Value::from("verdict"));
    assert_that!(record["meta"]["judge_model"]).is_equal_to(Value::from(arg(judge)));
    let sha = record["meta"]["rubric_sha256"].as_str().unwrap_or_else(|| panic!("no rubric sha in {record}"));
    assert_that!(sha.len()).is_equal_to(64);
    assert_that!(run.join("reference/final/01-s01.png").is_file()).is_true();
    assert_that!(run.join("reference/step-001/01-s01.png").is_file()).is_true();
    let report = fs::read_to_string(run.join("report.html")).unwrap_or_else(|e| panic!("report.html: {e}"));
    assert_that!(report.as_str()).contains("Content-Security-Policy");
    assert_that!(report.as_str()).contains("id=\"final\"");
    assert_that!(report.as_str()).contains("headline");
    assert_that!(report.as_str()).does_not_contain("<script");
}

#[test]
#[ignore = "needs OKU_FAKE_AGENT, run by just replay-smoke"]
fn replay_smoke_with_fake_judge_writes_scores() {
    let s = setup("replay-judge", "fake-agent.json");
    let scn = judged_scenario(&s.dir);
    let judge = fixture("fake-judge.sh");
    let out = replay_judged(&s, &[arg(&scn), "--judge", arg(&judge)]);
    assert_success("replay run", &out, &[]);
    assert_fake_judged(&agent_dir(&s.dir.join("scn/runs")), &judge);
}

#[test]
#[ignore = "needs OKU_FAKE_AGENT, run by just replay-smoke"]
fn replay_judge_hang_is_unjudged() {
    let s = setup("replay-judge-hang", "fake-agent.json");
    let scn = scenario(&s.dir, Some(ONE_STEP));
    let hang = fixture("hang.sh");
    let started = Instant::now();
    let args = [arg(&scn), "--judge", arg(&hang), "--judge-timeout", "1", "--final-judge-timeout", "1"];
    let out = replay_judged(&s, &args);
    assert_success("replay run", &out, &[]);
    assert_that!(started.elapsed()).is_less_than(Duration::from_secs(120));
    let record = json(&agent_dir(&s.dir.join("scn/runs")).join("run.json"));
    let unjudged = serde_json::json!({ "status": "unjudged", "raw": "", "reason": "judge-timeout" });
    assert_that!(record["steps"][0]["judged"]).is_equal_to(unjudged.clone());
    assert_that!(record["final_judged"]).is_equal_to(unjudged);
}

#[test]
#[ignore = "needs OKU_FAKE_AGENT, run by just replay-smoke"]
fn replay_no_judge_leaves_the_run_unjudged() {
    let s = setup("replay-no-judge", "fake-agent.json");
    let scn = scenario(&s.dir, None);
    assert_success("replay run", &replay(&s, &[arg(&scn), "--steps", "1"]), &[]);
    let run = agent_dir(&s.dir.join("scn/runs"));
    let record = json(&run.join("run.json"));
    assert_that!(record["steps"][0]["judged"]).is_equal_to(Value::Null);
    assert_that!(record["final_judged"]).is_equal_to(Value::Null);
    assert_that!(record["meta"]["judge_model"]).is_equal_to(Value::Null);
    assert_that!(run.join("reference").exists()).is_false();
}

#[test]
#[ignore = "needs OKU_FAKE_AGENT, run by just replay-smoke"]
fn replay_judge_rejudges_a_run_in_place() {
    let s = setup("replay-rejudge", "fake-agent.json");
    let scn = judged_scenario(&s.dir);
    assert_success("replay run", &replay(&s, &[arg(&scn)]), &[]);
    let run = agent_dir(&s.dir.join("scn/runs"));
    let judge = fixture("fake-judge.sh");
    assert_success("replay judge", &rejudge(&s, &run, &scn, &judge), &[]);
    assert_fake_judged(&run, &judge);
}

/// `replay judge` of `run` against `scn` with the judge `judge`.
fn rejudge(s: &Setup, run: &Path, scn: &Path, judge: &Path) -> Output {
    oku_slides(&s.dir, "en")
        .env("OKU_SLIDES_PATHS__DECKS", s.dir.join("decks"))
        .env("OKU_TEST_JUDGE_MARK", s.dir.join("judge-mark"))
        .args(["replay", "judge", arg(run), "--scenario", arg(scn), "--judge", arg(judge)])
        .output()
        .unwrap_or_else(|e| panic!("replay judge: {e}"))
}

#[test]
#[ignore = "needs OKU_FAKE_AGENT, run by just replay-smoke"]
fn replay_judge_interrupted_attributes_no_verdict_to_a_judge_that_did_not_give_it() {
    let s = setup("replay-rejudge-interrupted", "fake-agent.json");
    let scn = judged_scenario(&s.dir);
    let first = fixture("fake-judge.sh");
    assert_success("replay run", &replay_judged(&s, &[arg(&scn), "--judge", arg(&first)]), &[]);
    let run = agent_dir(&s.dir.join("scn/runs"));
    assert_fake_judged(&run, &first);
    // The second judge answers the first step, then kills `replay judge` on its next call.
    let out = rejudge(&s, &run, &scn, &fixture("dying-judge.sh"));
    assert!(!out.status.success(), "{}", describe("replay judge", &out));
    let record = json(&run.join("run.json"));
    assert_that!(record["meta"]["judge_model"]).is_equal_to(Value::Null);
    assert_that!(record["meta"]["rubric_sha256"]).is_equal_to(Value::Null);
    assert_that!(record["final_judged"]).is_equal_to(Value::Null);
    let steps = record["steps"].as_array().unwrap_or_else(|| panic!("steps in {record}"));
    assert_that!(steps[0]["judged"]["samples"][0]["summary"]).is_equal_to(Value::from("the second judge"));
    for step in steps {
        // No verdict of the first judge is left beside the second one's.
        assert_that!(step["judged"]["samples"][0]["summary"]).is_not_equal_to(Value::from("a tidy deck"));
        let file = run.join(format!("step-{:03}/judge.json", step["id"].as_u64().unwrap_or(0)));
        assert_that!(file.is_file()).is_equal_to(!step["judged"].is_null());
        let saved = json(&run.join(format!("step-{:03}/step.json", step["id"].as_u64().unwrap_or(0))));
        assert_that!(saved["judged"]).is_equal_to(step["judged"].clone());
    }
}

#[test]
#[ignore = "needs OKU_FAKE_AGENT, run by just replay-smoke"]
fn replay_judge_other_scenario_is_refused() {
    let s = setup("replay-rejudge-other", "fake-agent.json");
    let scn = scenario(&s.dir, Some(TWO_STEPS));
    assert_success("replay run", &replay(&s, &[arg(&scn)]), &[]);
    let run = agent_dir(&s.dir.join("scn/runs"));
    let other = s.dir.join("other.toml");
    fs::write(&other, "name = \"other\"\n\n[[steps]]\nid = 1\nprompt = \"x\"\n")
        .unwrap_or_else(|e| panic!("other: {e}"));
    let out = oku_slides(&s.dir, "en")
        .env("OKU_SLIDES_PATHS__DECKS", s.dir.join("decks"))
        .args(["replay", "judge", arg(&run), "--scenario", arg(&other), "--judge", arg(&fixture("fake-judge.sh"))])
        .output()
        .unwrap_or_else(|e| panic!("replay judge: {e}"));
    assert!(!out.status.success(), "{}", describe("replay judge", &out));
    assert_that!(String::from_utf8_lossy(&out.stderr).into_owned()).contains("other");
}

#[test]
#[ignore = "needs OKU_FAKE_AGENT, run by just replay-smoke"]
fn replay_judge_final_only_judges_the_final_deck_with_its_samples_and_drops_step_verdicts() {
    let s = setup("replay-rejudge-final-only", "fake-agent.json");
    let scn = judged_scenario(&s.dir);
    let judge = fixture("fake-judge.sh");
    assert_success("replay run", &replay_judged(&s, &[arg(&scn), "--judge", arg(&judge)]), &[]);
    let run = agent_dir(&s.dir.join("scn/runs"));
    let out = oku_slides(&s.dir, "en")
        .env("OKU_SLIDES_PATHS__DECKS", s.dir.join("decks"))
        .args(["replay", "judge", arg(&run), "--scenario", arg(&scn), "--judge", arg(&judge)])
        .args(["--final-only", "--final-judge-samples", "3"])
        .output()
        .unwrap_or_else(|e| panic!("replay judge: {e}"));
    assert_success("replay judge --final-only", &out, &[]);
    let record = json(&run.join("run.json"));
    assert_that!(record["final_judged"]["samples"].as_array().map(Vec::len)).is_equal_to(Some(3));
    assert_that!(record["meta"]["judge_model"]).is_equal_to(Value::from(arg(&judge)));
    let steps = record["steps"].as_array().unwrap_or_else(|| panic!("steps in {record}"));
    for step in steps {
        assert_that!(step["judged"]).is_equal_to(Value::Null);
        let file = run.join(format!("step-{:03}/judge.json", step["id"].as_u64().unwrap_or(0)));
        assert_that!(file.is_file()).is_false();
    }
}

#[test]
#[ignore = "needs OKU_FAKE_AGENT, run by just replay-smoke"]
fn replay_no_judge_still_writes_the_report() {
    let s = setup("replay-report", "fake-agent.json");
    let scn = judged_scenario(&s.dir);
    assert_success("replay run", &replay(&s, &[arg(&scn)]), &[]);
    let run = agent_dir(&s.dir.join("scn/runs"));
    let report = fs::read_to_string(run.join("report.html")).unwrap_or_else(|e| panic!("report.html: {e}"));
    assert_that!(report.as_str()).contains("id=\"step-1\"");
    assert_that!(report.as_str()).contains("step-001/slides/");
}

#[test]
#[ignore = "needs OKU_FAKE_AGENT, run by just replay-smoke"]
fn replay_compare_writes_the_page_and_prints_a_row_per_run() {
    let s = setup("replay-compare", "fake-agent.json");
    let scn = judged_scenario(&s.dir);
    let judge = fixture("fake-judge.sh");
    let (out_a, out_b) = (s.dir.join("runs-a"), s.dir.join("runs-b"));
    for out in [&out_a, &out_b] {
        let run = replay_judged(&s, &[arg(&scn), "--judge", arg(&judge), "--out", arg(out)]);
        assert_success("replay run", &run, &[]);
    }
    let (a, b) = (agent_dir(&out_a), agent_dir(&out_b));
    let page = s.dir.join("cmp/compare.html");
    fs::create_dir_all(s.dir.join("cmp")).unwrap_or_else(|e| panic!("cmp: {e}"));
    let compare = oku_slides(&s.dir, "en")
        .env("OKU_SLIDES_PATHS__DECKS", s.dir.join("decks"))
        .args(["replay", "compare", arg(&a), arg(&b), "--out", arg(&page)])
        .output()
        .unwrap_or_else(|e| panic!("replay compare: {e}"));
    assert_success("replay compare", &compare, &[]);
    let stdout = String::from_utf8_lossy(&compare.stdout);
    assert_that!(stdout.matches("overall score").count()).is_equal_to(2);
    let html = fs::read_to_string(&page).unwrap_or_else(|e| panic!("compare.html: {e}"));
    assert_that!(html.as_str()).contains("Content-Security-Policy");
    assert_that!(html.as_str()).contains("../runs-a/");
    assert_that!(html.as_str()).does_not_contain("<script");
}

#[test]
#[ignore = "needs OKU_FAKE_AGENT, run by just replay-smoke"]
fn replay_judge_failure_still_leaves_the_report_of_the_steps() {
    let s = setup("replay-judge-fails", "fake-agent.json");
    let body = fs::read_to_string(repo().join("fixtures/replay/smoke/scenario.toml"))
        .unwrap_or_else(|e| panic!("smoke scenario: {e}"))
        .replacen("locale = \"en\"\n", "locale = \"en\"\nreference_dir = \"refs\"\n", 1);
    // A symbolic link is refused by the reference copy, after the steps ran.
    fs::create_dir_all(s.dir.join("scn/refs")).unwrap_or_else(|e| panic!("refs: {e}"));
    std::os::unix::fs::symlink(fixture("smoke/logo.png"), s.dir.join("scn/refs/x.png"))
        .unwrap_or_else(|e| panic!("symlink: {e}"));
    let scn = scenario(&s.dir, Some(&body));
    let out = replay_judged(&s, &[arg(&scn), "--judge", arg(&fixture("fake-judge.sh"))]);
    assert_that!(out.status.success()).is_false();
    let run = agent_dir(&s.dir.join("scn/runs"));
    let report = fs::read_to_string(run.join("report.html")).unwrap_or_else(|e| panic!("report.html: {e}"));
    assert_that!(report.as_str()).contains("id=\"step-1\"");
}

/// The one timestamped folder of a run under `out`.
fn stamped_dir(out: &Path) -> PathBuf {
    let runs: Vec<PathBuf> = fs::read_dir(out)
        .unwrap_or_else(|e| panic!("{}: {e}", out.display()))
        .map(|e| e.unwrap_or_else(|e| panic!("entry: {e}")).path())
        .collect();
    assert_that!(runs).has_length(1);
    runs[0].clone()
}

#[test]
#[ignore = "needs OKU_FAKE_AGENT, run by just replay-smoke"]
fn replay_two_agents_write_matrix_with_two_rows() {
    let s = setup("replay-two", "fake-agent.json");
    let scn = judged_scenario(&s.dir);
    let judge = fixture("fake-judge.sh");
    let out = replay_judged(&s, &[arg(&scn), "--agent", "fake", "--agent", "fake-bis", "--judge", arg(&judge)]);
    assert_success("replay run", &out, &[]);
    let stamped = stamped_dir(&s.dir.join("scn/runs"));
    for agent in ["fake", "fake-bis"] {
        assert_that!(stamped.join(agent).join("run.json").is_file()).is_true();
        assert_that!(stamped.join(agent).join("report.html").is_file()).is_true();
    }
    let matrix = json(&stamped.join("matrix.json"));
    let runs = matrix["runs"].as_array().unwrap_or_else(|| panic!("runs in {matrix}"));
    assert_that!(runs).has_length(2);
    assert_that!(runs[0]["agent"]["complex"]).is_equal_to(Value::from("fake"));
    assert_that!(runs[1]["agent"]["complex"]).is_equal_to(Value::from("fake-bis"));
    let page = fs::read_to_string(stamped.join("report.html")).unwrap_or_else(|e| panic!("report.html: {e}"));
    assert_that!(page.as_str()).contains("fake-bis");
    assert_that!(page.as_str()).contains("Content-Security-Policy");
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    assert_that!(stdout.as_str()).contains("fake-bis");
}

#[test]
#[ignore = "needs OKU_FAKE_AGENT, run by just replay-smoke"]
fn replay_broken_agent_is_kept_failed_and_others_run() {
    let s = setup("replay-broken", "fake-agent.json");
    let scn = scenario(&s.dir, None);
    let started = Instant::now();
    let out = replay(&s, &[arg(&scn), "--agent", "fake-broken", "--agent", "fake", "--step-timeout-ms", "60000"]);
    assert!(!out.status.success(), "{}", describe("replay run", &out));
    assert_that!(started.elapsed()).is_less_than(Duration::from_secs(30));
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    let shown = format!("{stdout}{stderr}");
    assert_that!(shown.as_str()).contains("fake-broken");
    assert_that!(shown.to_lowercase().as_str()).does_not_contain("timeout");
    let stamped = stamped_dir(&s.dir.join("scn/runs"));
    assert_that!(stamped.join("fake-broken").is_dir()).is_true();
    let broken = json(&stamped.join("fake-broken/run.json"));
    let failed = broken["steps"].as_array().and_then(|steps| steps.first()).map(|step| step["error"].clone());
    assert_that!(failed.as_ref().is_some_and(Value::is_string)).is_true();
    let record = json(&stamped.join("fake/run.json"));
    assert_that!(record["steps"].as_array().map(Vec::len)).is_equal_to(Some(3));
    // One completed run is not a matrix.
    assert_that!(stamped.join("matrix.json").exists()).is_false();
}

#[test]
#[ignore = "needs OKU_FAKE_AGENT, run by just replay-smoke"]
fn replay_routed_pair_without_a_router_model_is_refused_before_any_step() {
    let s = setup("replay-no-router", "fake-agent.json");
    let scn = scenario(&s.dir, Some("name = \"one\"\n\n[[steps]]\nid = 1\nprompt = \"first\"\n"));
    // No model on disk and a hub that refuses at once: the router cannot load.
    let out = command(&s)
        .env("OKU_SLIDES_MODELS__HUB_URL", "http://127.0.0.1:9")
        .env("OKU_SLIDES_MODELS__DOWNLOAD_RETRIES", "0")
        .args([arg(&scn), "--agent", "fake-bis+fake", "--no-judge"])
        .output()
        .unwrap_or_else(|e| panic!("replay run: {e}"));
    assert!(!out.status.success(), "{}", describe("replay run", &out));
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    assert_that!(stderr.as_str()).contains("The turn router cannot run");
    for log in [s.log.clone(), s.dir.join("fake-agent-bis.log")] {
        let said = fs::read_to_string(&log).unwrap_or_default();
        assert_that!(said.as_str()).does_not_contain("session/prompt");
    }
}

#[test]
#[ignore = "needs OKU_FAKE_AGENT, run by just replay-smoke"]
fn replay_same_preset_two_models_get_two_folders() {
    let s = setup("replay-models", "fake-agent-models.json");
    let scn = scenario(&s.dir, Some(ONE_STEP));
    let out = replay(&s, &[arg(&scn), "--agent", "fake:m1", "--agent", "fake:m2"]);
    assert_success("replay run", &out, &[]);
    let stamped = stamped_dir(&s.dir.join("scn/runs"));
    assert_that!(stamped.join("fake-m1/run.json").is_file()).is_true();
    assert_that!(stamped.join("fake-m2/run.json").is_file()).is_true();
    let matrix = json(&stamped.join("matrix.json"));
    assert_that!(matrix["runs"].as_array().map(Vec::len)).is_equal_to(Some(2));
}

/// Regression t-2008: an asked model the agent does not offer fails the step, naming both.
#[test]
#[ignore = "needs OKU_FAKE_AGENT, run by just replay-smoke"]
fn replay_model_the_agent_does_not_offer_fails_the_step() {
    let s = setup("replay-model-not-offered", "fake-agent-models.json");
    let scn = scenario(&s.dir, Some(ONE_STEP));
    let out = replay_fr(&s, &[arg(&scn), "--agent", "fake:m3"]);
    assert!(!out.status.success(), "{}", describe("replay run", &out));
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    assert_that!(stderr.as_str()).contains("L’agent a tourné sur le modèle m1, pas sur m3");
    let stamped = stamped_dir(&s.dir.join("scn/runs"));
    let record = json(&stamped.join("fake-m3/run.json"));
    let failed = record["steps"].as_array().and_then(|steps| steps.first()).map(|step| step["error"].clone());
    assert_that!(failed.as_ref().is_some_and(Value::is_string)).is_true();
}

#[test]
#[ignore = "needs OKU_FAKE_AGENT, run by just replay-smoke"]
fn replay_duplicate_agent_is_refused() {
    let s = setup("replay-duplicate", "fake-agent.json");
    let scn = scenario(&s.dir, None);
    let out = replay_fr(&s, &[arg(&scn), "--agent", "fake", "--agent", "fake"]);
    assert!(!out.status.success(), "{}", describe("replay run", &out));
    assert_that!(String::from_utf8_lossy(&out.stderr).into_owned()).contains("donné deux fois");
    assert_that!(s.dir.join("scn/runs").exists()).is_false();
    assert_that!(s.log.exists()).is_false();
}

/// `replay run` in French with `args`, not judged.
fn replay_fr(s: &Setup, args: &[&str]) -> Output {
    command(s)
        .env("OKU_SLIDES_I18N__LOCALE", "fr")
        .args(args)
        .arg("--no-judge")
        .output()
        .unwrap_or_else(|e| panic!("replay: {e}"))
}

#[test]
#[ignore = "needs OKU_FAKE_AGENT, run by just replay-smoke"]
fn replay_unknown_preset_is_refused_before_any_agent_runs() {
    let s = setup("replay-unknown-preset", "fake-agent.json");
    let scn = scenario(&s.dir, None);
    let out = replay_fr(&s, &[arg(&scn), "--agent", "fake", "--agent", "nosuch"]);
    assert!(!out.status.success(), "{}", describe("replay run", &out));
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    assert_that!(stderr.as_str()).contains("Aucun préréglage d'agent « nosuch »");
    assert_that!(s.dir.join("scn/runs").exists()).is_false();
    assert_that!(s.log.exists()).is_false();
}

#[test]
#[ignore = "needs OKU_FAKE_AGENT, run by just replay-smoke"]
fn replay_shared_refusal_comes_once_before_any_agent_runs() {
    let s = setup("replay-shared-refusal", "fake-agent.json");
    let scn = scenario(&s.dir, None);
    let out = replay_fr(&s, &[arg(&scn), "--agent", "fake", "--agent", "fake-bis", "--from", "99"]);
    assert!(!out.status.success(), "{}", describe("replay run", &out));
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    assert_that!(stderr.as_str()).contains("Aucune étape du scénario dans 99");
    assert_that!(stderr.matches("Aucune étape").count()).is_equal_to(1);
    assert_that!(s.dir.join("scn/runs").exists()).is_false();
    assert_that!(s.log.exists()).is_false();
}

#[test]
#[ignore = "needs OKU_FAKE_AGENT, run by just replay-smoke"]
fn replay_base_failed_step_is_refused() {
    let s = setup("replay-base-failed", "fake-agent.json");
    let scn = scenario(&s.dir, Some(TWO_STEPS));
    let first_out = s.dir.join("first");
    assert_success("first run", &replay(&s, &[arg(&scn), "--steps", "1", "--out", arg(&first_out)]), &[]);
    let base = agent_dir(&first_out);
    let mut record = json(&base.join("run.json"));
    record["steps"][0]["error"] = Value::from("the agent stopped");
    fs::write(base.join("run.json"), record.to_string()).unwrap_or_else(|e| panic!("run.json: {e}"));
    let before = log(&s);
    let out = replay_fr(&s, &[arg(&scn), "--from", "2", "--base", arg(&base)]);
    assert!(!out.status.success(), "{}", describe("replay run", &out));
    assert_that!(String::from_utf8_lossy(&out.stderr).into_owned()).contains("impossible d'en repartir");
    assert_that!(log(&s)).is_equal_to(before);
}

/// `replay train` in English from inside the test folder (never the repository), judged by the fake judge.
fn train(s: &Setup, optimizer: &str, args: &[&str]) -> Output {
    train_in(s, "en", optimizer, args)
}

/// `replay train` in `locale`, as [`train`].
fn train_in(s: &Setup, locale: &str, optimizer: &str, args: &[&str]) -> Output {
    train_env(s, locale, &[], optimizer, args)
}

/// `replay train` in `locale` with `envs` set, as [`train`].
fn train_env(s: &Setup, locale: &str, envs: &[(&str, &str)], optimizer: &str, args: &[&str]) -> Output {
    let mut cmd = oku_slides(&s.dir, locale);
    cmd.envs(envs.iter().copied())
        .current_dir(&*s.dir)
        .env("OKU_SLIDES_PATHS__DECKS", s.dir.join("decks"))
        .arg("--fonts")
        .arg(fonts())
        .args(["replay", "train"])
        .args(args)
        .args(["--judge", arg(&fixture("fake-judge.sh")), "--optimizer", arg(&fixture(optimizer))])
        .args(["--max-cost", "100", "--allow-unknown-cost"]);
    cmd.output().unwrap_or_else(|e| panic!("replay train: {e}"))
}

/// A two-step scenario and a base run of its first step, for a holdout starting at step 2.
fn train_setup(name: &str) -> (Setup, PathBuf, PathBuf) {
    let s = setup(name, "fake-agent.json");
    let scn = scenario(&s.dir, Some(TWO_STEPS));
    let first_out = s.dir.join("base");
    assert_success("base run", &replay(&s, &[arg(&scn), "--steps", "1", "--out", arg(&first_out)]), &[]);
    let base = agent_dir(&first_out);
    (s, scn, base)
}

#[test]
#[ignore = "needs OKU_FAKE_AGENT, run by just replay-smoke"]
fn replay_train_two_iterations_with_fakes() {
    let status = git_status();
    let (s, scn, base) = train_setup("replay-train");
    let args = [arg(&scn), "--base", arg(&base), "--train", "1", "--holdout", "2", "--iterations", "2"];
    let out = train(&s, "fake-optimizer.sh", &args);
    assert_success("replay train", &out, &[]);
    let dir = s.dir.join("scn/train");
    let log = json(&dir.join("train.json"));
    let iterations = log["iterations"].as_array().unwrap_or_else(|| panic!("iterations in {log}"));
    let numbers: Vec<u64> = iterations.iter().filter_map(|it| it["n"].as_u64()).collect();
    assert_that!(numbers).is_equal_to(vec![0, 1, 2]);
    assert_that!(iterations[1]["rationale"]).is_equal_to(Value::from("One idea per slide reads better."));
    let design = fs::read_to_string(dir.join("variant-01/instructions/design.md")).unwrap_or_else(|e| panic!("{e}"));
    assert_that!(design.as_str()).ends_with("Prefer one idea per slide.\n");
    assert_that!(dir.join("evidence-01").is_dir()).is_true();
    assert_that!(dir.join("report.html").is_file()).is_true();
    assert_that!(git_status()).is_equal_to(status);
}

#[test]
#[ignore = "needs OKU_FAKE_AGENT, run by just replay-smoke"]
fn replay_train_resume_reuses_the_finished_baseline_runs() {
    let s = setup("replay-train-resume", "fake-agent.json");
    let body =
        "name = \"two\"\n\n[[steps]]\nid = 1\nprompt = \"first\"\n\n[[steps]]\nid = 2\nprompt = \"zebra holdout\"\n";
    let scn = scenario(&s.dir, Some(body));
    let first_out = s.dir.join("base");
    assert_success("base run", &replay(&s, &[arg(&scn), "--steps", "1", "--out", arg(&first_out)]), &[]);
    let base = agent_dir(&first_out);
    let args = [arg(&scn), "--base", arg(&base), "--train", "1", "--holdout", "2", "--iterations", "1"];
    // The judge fails on the holdout step: the baseline stops after its two train runs.
    let out = train_env(&s, "en", &[("OKU_TEST_JUDGE_FAIL_ON", "zebra holdout")], "fake-optimizer.sh", &args);
    assert!(!out.status.success(), "{}", describe("replay train", &out));
    let dir = s.dir.join("scn/train");
    let spent = json(&dir.join("train.json"))["cost"]["known_usd"].as_f64().unwrap_or_default();
    let out = train(&s, "fake-optimizer.sh", &[&args[..], &["--resume"]].concat());
    assert_success("replay train --resume", &out, &[]);
    let log = json(&dir.join("train.json"));
    let reused = log["resumes"][0]["reused"].as_array().map(Vec::len);
    assert_that!(reused).is_equal_to(Some(2));
    let numbers: Vec<u64> =
        log["iterations"].as_array().into_iter().flatten().filter_map(|it| it["n"].as_u64()).collect();
    assert_that!(numbers).is_equal_to(vec![0, 1]);
    assert_that!(log["cost"]["known_usd"].as_f64().unwrap_or_default()).is_greater_than(spent);
    // Three runs before, then the holdout and one iteration's two: numbered on.
    let runs = fs::read_dir(dir.join("runs")).map(Iterator::count).unwrap_or_default();
    assert_that!(runs).is_equal_to(6);
}

#[test]
#[ignore = "needs OKU_FAKE_AGENT, run by just replay-smoke"]
fn replay_train_resume_without_a_training_is_refused() {
    let (s, scn, base) = train_setup("replay-train-resume-none");
    let args = [arg(&scn), "--base", arg(&base), "--train", "1", "--holdout", "2", "--resume"];
    let out = train(&s, "fake-optimizer.sh", &args);
    assert!(!out.status.success(), "{}", describe("replay train", &out));
    assert_that!(s.dir.join("scn/train/runs").exists()).is_false();
}

#[test]
#[ignore = "needs OKU_FAKE_AGENT, run by just replay-smoke"]
fn replay_train_missing_holdout_checkpoint_is_refused_before_launch() {
    let s = setup("replay-train-no-base", "fake-agent.json");
    let scn = scenario(&s.dir, Some(TWO_STEPS));
    let out = train(&s, "fake-optimizer.sh", &[arg(&scn), "--train", "1", "--holdout", "2"]);
    assert!(!out.status.success(), "{}", describe("replay train", &out));
    assert_that!(s.log.exists()).is_false();
    assert_that!(s.dir.join("scn/train").exists()).is_false();
}

#[test]
#[ignore = "needs OKU_FAKE_AGENT, run by just replay-smoke"]
fn replay_train_optimizer_writes_outside_is_rejected() {
    let (s, scn, base) = train_setup("replay-train-evil");
    let args = [arg(&scn), "--base", arg(&base), "--train", "1", "--holdout", "2", "--iterations", "2"];
    let out = train_in(&s, "fr", "fake-optimizer-evil.sh", &args);
    assert!(!out.status.success(), "{}", describe("replay train", &out));
    assert_that!(String::from_utf8_lossy(&out.stderr).into_owned()).contains("hors de son dossier de variante");
    let dir = s.dir.join("scn/train");
    let log = json(&dir.join("train.json"));
    assert_that!(log["best"].as_str().map(|b| b.ends_with("variant-00"))).is_equal_to(Some(true));
    assert_that!(log["iterations"].as_array().map(Vec::len)).is_equal_to(Some(2));
    assert_that!(dir.join("report.html").is_file()).is_true();
}

#[test]
#[ignore = "needs OKU_FAKE_AGENT, run by just replay-smoke"]
fn replay_train_from_first_step_needs_no_checkpoint() {
    let s = setup("replay-train-first", "fake-agent.json");
    let scn = scenario(&s.dir, Some(TWO_STEPS));
    let out = train(&s, "fake-optimizer.sh", &[arg(&scn), "--train", "1", "--holdout", "1..2", "--iterations", "1"]);
    assert_success("replay train", &out, &[]);
    assert_that!(s.dir.join("scn/train/train.json").is_file()).is_true();
}

#[test]
fn replay_train_tracked_out_is_refused() {
    let dir = workdir("replay-train-tracked");
    let git = |args: &[&str]| {
        let out = Command::new("git").current_dir(&*dir).args(args).output().unwrap_or_else(|e| panic!("git: {e}"));
        assert!(out.status.success(), "{}", describe("git", &out));
    };
    git(&["init", "-q"]);
    let scn = scenario(&dir, Some(TWO_STEPS));
    let out = oku_slides(&dir, "fr")
        .current_dir(&*dir)
        .env("OKU_SLIDES_PATHS__DECKS", dir.join("decks"))
        .args(["replay", "train", arg(&scn), "--train", "1", "--holdout", "2", "--max-cost", "1"])
        .output()
        .unwrap_or_else(|e| panic!("replay train: {e}"));
    assert!(!out.status.success(), "{}", describe("replay train", &out));
    assert_that!(String::from_utf8_lossy(&out.stderr).into_owned()).contains("n'est pas ignoré");
    assert_that!(dir.join("scn/train").exists()).is_false();
}

#[test]
#[ignore = "needs OKU_FAKE_AGENT, run by just replay-smoke"]
fn replay_train_into_a_used_folder_is_refused_before_launch() {
    let (s, scn, base) = train_setup("replay-train-again");
    let args = [arg(&scn), "--base", arg(&base), "--train", "1", "--holdout", "2", "--iterations", "1"];
    assert_success("first training", &train(&s, "fake-optimizer.sh", &args), &[]);
    let before = log(&s);
    let out = train(&s, "fake-optimizer.sh", &args);
    assert!(!out.status.success(), "{}", describe("second training", &out));
    assert_that!(log(&s)).is_equal_to(before);
    assert_that!(s.dir.join("scn/train/variant-02").exists()).is_false();
}

#[test]
#[ignore = "needs OKU_FAKE_AGENT, run by just replay-smoke"]
fn replay_train_planted_evidence_folder_is_refused_not_merged() {
    let (s, scn, base) = train_setup("replay-train-planted");
    let planted = s.dir.join("scn/train/evidence-01");
    fs::create_dir_all(&planted).unwrap_or_else(|e| panic!("mkdir: {e}"));
    fs::write(planted.join("note.md"), "planted").unwrap_or_else(|e| panic!("write: {e}"));
    let args = [arg(&scn), "--base", arg(&base), "--train", "1", "--holdout", "2", "--iterations", "1"];
    assert_success("replay train", &train(&s, "fake-optimizer.sh", &args), &[]);
    let names: Vec<String> = fs::read_dir(&planted)
        .unwrap_or_else(|e| panic!("{e}"))
        .filter_map(|e| e.ok().map(|e| e.file_name().to_string_lossy().into_owned()))
        .collect();
    assert_that!(names).is_equal_to(vec!["note.md".to_owned()]);
    let log = json(&s.dir.join("scn/train/train.json"));
    assert_that!(log["iterations"][1]["reason"].as_str().map(|r| r.starts_with("optimizer:"))).is_equal_to(Some(true));
    assert_that!(log["cost"]["unknown_turns"].as_u64().map(|n| n >= 1)).is_equal_to(Some(true));
    // The optimizer never ran: the variant is the best's copy, unchanged.
    let design = fs::read_to_string(s.dir.join("scn/train/variant-01/instructions/design.md")).unwrap_or_default();
    assert_that!(design.contains("Prefer one idea per slide.")).is_false();
}
