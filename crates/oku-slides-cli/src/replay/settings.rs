//! The settings of one run: its own folders, the agents asked for, the scenario's language.

use std::path::Path;

use color_eyre::eyre::{Result, eyre};
use oku_slides_core::PackManifest;
use oku_slides_i18n::{Localize, Localizer};
use oku_slides_platform::Platform;
use oku_slides_platform::config::{Settings, Target};
use oku_slides_replay::{AgentSpec, ReplayError, Scenario, validate_variant, variant_hash, write_bytes};
use oku_slides_session::{PackLibrary, read_pack_dir};

use crate::replay::errors::{PackRefusedSnafu, ReplayCliError, UnknownPresetSnafu, localize_replay};

/// `base` with the run's folders under `root`, the targets of `agent` and the scenario's language.
///
/// Data, decks and instruction overrides live under `root`; the packs and themes derive from
/// its data folder. Usage is always recorded: the run reads each turn's cost from it.
///
/// The fulfilment judge is `fulfilment_judge`, off when `None`: the run never keeps the base's.
///
/// # Errors
/// `UnknownPreset` when a side of `agent` names no preset of `base`; `AgentSettings` when the
/// judge names an unknown or unconfined preset.
pub(crate) fn run_settings(
    base: &Settings,
    root: &Path,
    agent: &AgentSpec,
    fulfilment_judge: Option<&Target>,
    scenario: &Scenario,
) -> Result<Settings, ReplayCliError> {
    let mut settings = base.clone();
    for target in [&agent.simple, &agent.complex] {
        if settings.agent.preset(&target.preset).is_none() {
            let known: Vec<&str> = settings.agent.presets().map(|(id, _)| id).collect();
            return Err(UnknownPresetSnafu { preset: target.preset.clone(), known: known.join(", ") }.build().into());
        }
    }
    settings.agent.set_targets(agent.simple.clone(), agent.complex.clone())?;
    settings.agent.set_fulfilment_judge(fulfilment_judge.cloned())?;
    let paths = &mut settings.paths;
    // Downloaded models (the router's) stay the base's: a run must not fetch them again.
    paths.models = Some(base.paths.models());
    paths.data = Some(root.join("data"));
    paths.decks = Some(root.join("decks"));
    paths.instructions = Some(root.join("instructions"));
    paths.widgets = None;
    paths.layouts = None;
    paths.themes = None;
    if let Some(locale) = &scenario.locale {
        settings.i18n.locale = Some(locale.clone());
    }
    settings.usage.store_in_deck = true;
    Ok(settings)
}

/// Checks the variant folder as training does ([`validate_variant`]), then puts its
/// `instructions/` files and `packs/<name>/` packs in the run's folders; returns its
/// [`variant_hash`], recorded in `run.json`.
///
/// # Errors
/// A variant of the wrong layout (`VariantLayout`), an unreadable file, a failed write, or a pack
/// the library refuses (`PackRefused`).
pub(crate) fn install_variant(platform: &Platform, variant: &Path, l: &Localizer) -> Result<String> {
    let storage = &platform.storage;
    let hash = variant_hash(&validate_variant(variant, storage).map_err(|e| eyre!(localize_replay(&e, l)))?);
    let read = |path: &Path, e: &dyn std::fmt::Display| eyre!(localize_replay(&ReplayError::read(path, e), l));
    let list = |dir: &Path, dirs: bool| {
        let listed = if dirs { storage.list_dirs(dir) } else { storage.list_files(dir) };
        listed.map_err(|e| read(dir, &e))
    };
    let instructions = platform.settings.paths.instructions();
    for file in list(&variant.join("instructions"), false)? {
        let Some(name) = file.file_name() else { continue };
        let bytes = storage.read(&file).map_err(|e| read(&file, &e))?;
        write_bytes(storage, &instructions.join(name), bytes).map_err(|e| eyre!(localize_replay(&e, l)))?;
    }
    let library = PackLibrary::user(platform);
    let max = platform.settings.sources.max_sources_bytes();
    for dir in list(&variant.join("packs"), true)? {
        let refused = |diagnostics: String| {
            let error = PackRefusedSnafu { pack: dir.display().to_string(), diagnostics }.build();
            eyre!(ReplayCliError::from(error).localize(l))
        };
        let files = read_pack_dir(storage, &dir, max).map_err(|e| refused(e.localize(l)))?;
        let files = files.ok_or_else(|| refused(l.tr("cli-replay-no-manifest")))?;
        let id = PackManifest::from_files(&files).map_err(|e| refused(e.localize(l)))?.id;
        library.add_version(id, &files).map_err(|e| refused(e.localize(l)))?;
        library.set_current(id, &files.version()).map_err(|e| refused(e.localize(l)))?;
    }
    Ok(hash)
}

#[cfg(test)]
#[path = "settings_tests.rs"]
mod settings_tests;
