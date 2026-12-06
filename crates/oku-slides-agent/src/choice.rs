//! L'agent de l'app pour les réglages : est-il utilisable, son diagnostic, son lancement.
//!
//! Partagé (`Arc`) entre la pile et la boîte des réglages (`AppVoice`). L'agent et son modèle
//! se choisissent dans `config.toml` (`agent.simple`, `agent.complex`), jamais dans la boîte.

use std::path::Path;
use std::sync::Arc;

use oku_slides_i18n::{Localize, Localizer};
use oku_slides_mcp::AgentDiagnosis;
use oku_slides_platform::config::AgentPreset;
use oku_slides_platform::find_program;
use oku_slides_session::Platform;

use crate::error::Unusable;
use crate::{Launch, Link};

/// L'agent complexe des réglages, sa connexion, et ce qui en dépend.
#[derive(Debug)]
pub(crate) struct AgentChoice {
    platform: Platform,
    link: Link,
}

impl AgentChoice {
    /// L'agent complexe des réglages de `platform`, sur la connexion `link`.
    pub(crate) fn new(platform: &Platform, link: Link) -> Self {
        Self { platform: platform.clone(), link }
    }

    /// Le lancement de `preset`.
    pub(crate) fn launch_of(preset: &AgentPreset, platform: &Platform) -> Launch {
        // Never the data folder itself: it holds config.toml and the guide approvals.
        let process_dir = platform.settings.paths.data().join(crate::config::AGENT_PROCESS_DIR);
        Launch { path: Some(platform.program_path.clone()), ..Launch::for_preset(preset, process_dir) }
    }

    /// Pourquoi l'agent est inutilisable, localisé ; `None` s'il semble utilisable.
    ///
    /// Son programme est introuvable (chemin, ou nom cherché dans `PATH`) ; sinon l'échec récent
    /// de son dernier lancement. Peut bloquer : lit le disque.
    pub(crate) fn availability(&self) -> Option<String> {
        let preset = self.platform.settings.agent.complex_preset();
        let path = self.platform.program_path.get();
        let unusable = if find_program(&self.platform.storage, Path::new(&preset.command), path).is_none() {
            Some(Unusable::NotFound { command: preset.command.clone() })
        } else {
            self.link.failure()
        };
        unusable.map(|u| u.localize(&self.platform.live_localizer.current()))
    }

    /// The agent for the `diagnose` tool: preset, availability, stderr tail.
    ///
    /// May block: reads the disk (see [`AgentChoice::availability`]).
    pub(crate) fn diagnosis(&self) -> AgentDiagnosis {
        let agent = &self.platform.settings.agent;
        AgentDiagnosis {
            name: agent.complex_preset().name.clone(),
            unusable: self.availability(),
            stderr: self.link.stderr_tail(),
            preset: agent.complex().preset.clone(),
        }
    }

    /// La langue courante de l'interface.
    pub(crate) fn localizer(&self) -> Arc<Localizer> {
        self.platform.live_localizer.current()
    }
}

#[cfg(test)]
#[path = "choice_tests.rs"]
mod choice_tests;
