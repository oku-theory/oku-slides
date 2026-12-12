//! t-2065: replay scenarios pinned an old base, so new base widgets never reached a replay.
//!
//! A checkpoint (or scenario deck) stays pinned to the pack versions it was saved with, and the
//! adoption of the library's versions was an opt-in flag nobody passed: 267 of 269 judge steps
//! asking for a timeline ran on `cafccbcf` or `9090c375`. `replay run` now adopts every pack and
//! theme update before the first step; `--keep-pins` freezes the pins.
//! Run by `just replay-smoke` (needs `OKU_FAKE_AGENT`).

#[path = "../common/replay_support.rs"]
mod replay_support;

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use oku_slides_core::PackKind;
use oku_slides_session::PackManifest;

use serde_json::Value;
use speculoos::prelude::*;
use uuid::Uuid;

use self::replay_support::{agent_dir, arg, json, replay, scenario, setup};
use crate::common::{assert_success, oku_slides};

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
fn a_checkpoint_on_an_old_pack_runs_on_the_current_one_unless_pins_are_kept() {
    let s = setup("replay-keep-pins", "fake-agent-packs.json");
    let (id, ns) = (Uuid::new_v4(), "charte");
    let (old, v0) = pack_variant(&s.dir, "old", id, ns, None);
    let (new, v1) = pack_variant(&s.dir, "new", id, ns, Some(&v0));
    let body =
        format!("name = \"packs\"\n\n[[steps]]\nid = 1\nprompt = \"pin {ns}\"\n\n[[steps]]\nid = 2\nprompt = \"b\"\n");
    let scn = scenario(&s.dir, Some(&body));
    let first_out = s.dir.join("first");
    let first = replay(&s, &[arg(&scn), "--steps", "1", "--variant", arg(&old), "--out", arg(&first_out)]);
    assert_success("base run", &first, &[]);
    // A deck already on the current pins is a no-op for the adoption, not a failure.
    assert_that!(String::from_utf8_lossy(&first.stdout).into_owned()).contains("pins moved: 0");
    let base = agent_dir(&first_out);
    let resumed = |out: &Path, keep: bool| {
        let mut args = vec![arg(&scn), "--from", "2", "--base", arg(&base), "--variant", arg(&new), "--out", arg(out)];
        if keep {
            args.push("--keep-pins");
        }
        let run = replay(&s, &args);
        assert_success("resumed run", &run, &[("base run", &first)]);
        (run, agent_dir(out))
    };
    let (updated, updated_dir) = resumed(&s.dir.join("updated"), false);
    let (_, pinned_dir) = resumed(&s.dir.join("pinned"), true);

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
