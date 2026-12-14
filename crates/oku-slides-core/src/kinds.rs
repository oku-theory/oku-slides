//! Les kinds des packs intégrés `base` et `essentiel`, que le code Rust écrit ou reconnaît.
//!
//! Seul endroit où un kind intégré s'écrit en clair ; `kinds_tests`
//! vérifie que chacun vaut `qualify(pack, nom)`.

/// The built-in `base` widget pack: text, card, image, shape, chart, table, stack, icon, the
/// structure forms (timeline, process, team, before/after), key figures (stat), a closing band
/// (callout), a proportion or progress bar (bar), nodes joined by arrows (flow), options set
/// against criteria (compare) and an image in a device frame (device).
pub mod base {
    use crate::Namespace;

    /// L'espace de noms du pack.
    pub const NAMESPACE: &str = "base";
    /// Un texte riche.
    pub const TEXT: &str = "base/text";
    /// Une carte : surtitre, titre, corps.
    pub const CARD: &str = "base/card";
    /// Une image d'un asset du deck.
    pub const IMAGE: &str = "base/image";
    /// Une forme : rectangle, ellipse, ligne ou chemin.
    pub const SHAPE: &str = "base/shape";
    /// Un graphique dessiné par l'hôte.
    pub const CHART: &str = "base/chart";
    /// Un tableau de données.
    pub const TABLE: &str = "base/table";
    /// Une pile d'éléments en lignes, colonnes ou grille.
    pub const STACK: &str = "base/stack";
    /// Un pictogramme d'un sous-ensemble de Lucide, avec une légende optionnelle.
    pub const ICON: &str = "base/icon";
    /// Dated steps along a rule.
    pub const TIMELINE: &str = "base/timeline";
    /// Numbered steps joined by arrows.
    pub const PROCESS: &str = "base/process";
    /// People with a photo or initials; leads above the others as an org chart.
    pub const TEAM: &str = "base/team";
    /// Two panels, before and after, with an arrow between them.
    pub const BEFORE_AFTER: &str = "base/before-after";
    /// One to four key figures side by side, each a value with its label.
    pub const STAT: &str = "base/stat";
    /// A full-width band with one message, a tone and an optional icon.
    pub const CALLOUT: &str = "base/callout";
    /// One horizontal bar: the share of each part of a whole, or the progress toward a target.
    pub const BAR: &str = "base/bar";
    /// Nodes in columns by depth, joined by arrows: a flow with branches and merges.
    pub const FLOW: &str = "base/flow";
    /// Options set side by side against criteria, one of them recommended.
    pub const COMPARE: &str = "base/compare";
    /// An image in a phone, laptop or browser frame, with an optional caption.
    pub const DEVICE: &str = "base/device";
    /// One to four values within a range, each a ring or half ring with its value and label.
    pub const GAUGE: &str = "base/gauge";
    /// Every widget of the pack, in declaration order.
    pub const ALL: [&str; 19] = [
        TEXT,
        CARD,
        IMAGE,
        SHAPE,
        CHART,
        TABLE,
        STACK,
        ICON,
        TIMELINE,
        PROCESS,
        TEAM,
        BEFORE_AFTER,
        STAT,
        CALLOUT,
        BAR,
        FLOW,
        COMPARE,
        DEVICE,
        GAUGE,
    ];

    /// L'espace de noms `base`.
    #[must_use]
    pub fn namespace() -> Namespace {
        Namespace::builtin(NAMESPACE)
    }
}

/// Le pack de layouts intégré `essentiel` : titre, sommaire, chapitre, contenu, fin, vide.
pub mod essentiel {
    use crate::Namespace;

    /// L'espace de noms du pack.
    pub const NAMESPACE: &str = "essentiel";
    /// La slide de titre.
    pub const TITLE: &str = "essentiel/title";
    /// Le sommaire.
    pub const TOC: &str = "essentiel/toc";
    /// La slide de chapitre.
    pub const CHAPTER: &str = "essentiel/chapter";
    /// La slide de contenu.
    pub const CONTENT: &str = "essentiel/content";
    /// La slide de fin.
    pub const END: &str = "essentiel/end";
    /// La slide vide.
    pub const BLANK: &str = "essentiel/blank";
    /// Tous les layouts du pack, dans l'ordre de déclaration.
    pub const ALL: [&str; 6] = [TITLE, TOC, CHAPTER, CONTENT, END, BLANK];

    /// L'espace de noms `essentiel`.
    #[must_use]
    pub fn namespace() -> Namespace {
        Namespace::builtin(NAMESPACE)
    }
}

/// Vrai pour un kind livré par un pack intégré (`base` ou `essentiel`).
#[must_use]
pub fn is_builtin_kind(kind: &str) -> bool {
    base::ALL.contains(&kind) || essentiel::ALL.contains(&kind)
}

#[cfg(test)]
#[path = "kinds_tests.rs"]
mod kinds_tests;
