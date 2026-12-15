//! Messages de Typst : erreurs et avertissements, avec leur place dans les
//! sources et leurs indices. Ils se disent dans la langue de l'utilisateur.

use oku_slides_core::{PackKind, WidgetFile};
use oku_slides_i18n::{Localize, Localizer};

use crate::widget_probe::PROBE_PACK;

/// Gravité d'un message de Typst.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Severity {
    /// Error: the compilation fails.
    Error,
    /// Warning: the document is rendered anyway.
    Warning,
}

/// Position d'un message dans un fichier Typst, à partir de 1.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct SourceAt {
    /// Chemin dans le monde Typst, sans `/` initial (`packs/<id>/widgets/kpi.typ`).
    pub path: String,
    /// Line, starting at 1.
    pub line: usize,
    /// Colonne en caractères.
    pub column: usize,
}

/// Un message de Typst.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Diagnostic {
    /// Error or warning.
    pub severity: Severity,
    /// Fichier et ligne (`oku-slides/src/data.typ:12`), s'ils sont connus.
    pub place: Option<String>,
    /// Le message de Typst, tel quel (en anglais).
    pub message: String,
    /// Typst hints for fixing it, verbatim (in English).
    pub hints: Vec<String>,
    /// Fichier, ligne et colonne, s'ils sont connus.
    #[serde(default)]
    pub at: Option<SourceAt>,
    /// What the renderer itself reports, told in the user's language; `None` for Typst's own.
    #[serde(default)]
    pub cause: Option<Cause>,
}

/// A thing the renderer reports about the deck, beside what Typst says.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Cause {
    /// The image of an element could not be recolored and is drawn as it is.
    RecolorFailed {
        /// The element.
        element: String,
        /// The `recolor` choice it asked for.
        mode: String,
    },
}

impl Cause {
    /// The element the cause is about.
    #[must_use]
    pub fn element(&self) -> &str {
        match self {
            Self::RecolorFailed { element, .. } => element,
        }
    }
}

impl Localize for Diagnostic {
    fn localize(&self, l: &Localizer) -> String {
        let level = l.tr(match self.severity {
            Severity::Error => "diagnostic-error",
            Severity::Warning => "diagnostic-warning",
        });
        let mut out = match (&self.cause, &self.place) {
            (Some(Cause::RecolorFailed { mode, .. }), _) => {
                let message = l.tr_with("diagnostic-recolor-failed", &[("mode", mode.as_str().into())]);
                l.tr_with("diagnostic-unplaced", &[("level", level.into()), ("message", message.into())])
            }
            (None, Some(place)) => l.tr_with(
                "diagnostic",
                &[("level", level.into()), ("place", place.as_str().into()), ("message", self.message.as_str().into())],
            ),
            (None, None) => {
                l.tr_with("diagnostic-unplaced", &[("level", level.into()), ("message", self.message.as_str().into())])
            }
        };
        for hint in &self.hints {
            out.push_str("\n  ");
            out.push_str(&l.tr_with("diagnostic-hint", &[("hint", hint.as_str().into())]));
        }
        out
    }
}

impl Diagnostic {
    /// Le fichier de widget d'un pack où se trouve le message, s'il y en a un.
    #[must_use]
    pub fn widget_file(&self) -> Option<WidgetFile> {
        let path = if let Some(at) = &self.at {
            at.path.as_str()
        } else {
            let place = self.place.as_deref()?;
            place.split_once(':').map_or(place, |(path, _)| path)
        };
        let rest = path.trim_start_matches('/').strip_prefix("packs/")?;
        let (_, rest) = rest.split_once('/')?;
        // Le dossier des fichiers dit la sorte du pack : `widgets/` ou `layouts/`.
        let file = PackKind::ALL.into_iter().find_map(|k| rest.strip_prefix(k.files_dir())?.strip_prefix('/'))?;
        WidgetFile::from_file_name(file)
    }

    /// Une erreur sur le fichier de widget `name`, sans position.
    pub fn widget_error(name: &WidgetFile, message: impl Into<String>) -> Self {
        Self {
            severity: Severity::Error,
            place: Some(format!("packs/{PROBE_PACK}/widgets/{}", name.file_name())),
            message: message.into(),
            hints: Vec::new(),
            at: None,
            cause: None,
        }
    }
}

impl std::fmt::Display for Diagnostic {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.localize(oku_slides_i18n::english()))
    }
}
