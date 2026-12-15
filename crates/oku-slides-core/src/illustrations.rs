//! The illustrations bundled with the `base/image` widget, for the agent to choose from.
//!
//! The drawings live in the base pack (`widgets/_commun.typ`, original CC0 work in the theme's
//! colors); this catalog says what each one means. A render test keeps its names equal to the
//! `illustration` choice of the widget.

/// One bundled illustration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Illustration {
    /// Value of the `illustration` param of `base/image`.
    pub name: &'static str,
    /// Subjects it suits, for matching a slide's topic.
    pub tags: &'static [&'static str],
    /// What it shows.
    pub description: &'static str,
}

/// The catalog, in the widget's choice order.
pub const ILLUSTRATIONS: &[Illustration] = &[
    Illustration {
        name: "growth",
        tags: &["growth", "results", "sales", "progress", "kpi", "finance"],
        description: "Rising bars under an arrow that climbs.",
    },
    Illustration {
        name: "team",
        tags: &["team", "people", "culture", "hiring", "customers", "community"],
        description: "A group of three people, one in front.",
    },
    Illustration {
        name: "idea",
        tags: &["idea", "innovation", "insight", "vision", "brainstorm"],
        description: "A light bulb with rays.",
    },
    Illustration {
        name: "launch",
        tags: &["launch", "start", "release", "startup", "momentum"],
        description: "A rocket lifting off over clouds.",
    },
    Illustration {
        name: "network",
        tags: &["network", "integration", "platform", "partners", "ecosystem", "architecture"],
        description: "A hub linked to six nodes.",
    },
    Illustration {
        name: "target",
        tags: &["target", "goal", "objective", "focus", "strategy", "precision"],
        description: "A bullseye with an arrow.",
    },
    Illustration {
        name: "path",
        tags: &["roadmap", "journey", "plan", "milestones", "steps"],
        description: "A winding road with waypoints ending at a flag.",
    },
    Illustration {
        name: "shield",
        tags: &["security", "trust", "compliance", "risk", "quality", "safety"],
        description: "A shield with a check mark.",
    },
    Illustration {
        name: "cloud",
        tags: &["cloud", "data", "upload", "sync", "hosting", "software"],
        description: "A cloud with upload and download arrows.",
    },
    Illustration {
        name: "mountains",
        tags: &["challenge", "ambition", "outdoors", "landscape", "summit"],
        description: "Two peaks and a sun over a ground line.",
    },
    Illustration {
        name: "waves",
        tags: &["flow", "change", "market", "sea", "rhythm", "abstract"],
        description: "Three layers of waves, a calm abstract background.",
    },
];

/// The illustration called `name`.
#[must_use]
pub fn illustration(name: &str) -> Option<&'static Illustration> {
    ILLUSTRATIONS.iter().find(|i| i.name == name)
}

#[cfg(test)]
#[path = "illustrations_tests.rs"]
mod illustrations_tests;
