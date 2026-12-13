//! The A2UI surface of the deck's packs panel, and its events.
//!
//! Built from a view without text ([`DeckPacksView`]) and the host's
//! localizer at each use. Three sections in order: layouts, widgets, theme.
//! Each pinned pack is a card: name, short version, namespace, relation to
//! my version, then its actions, or its removal refusal in place of the
//! button; the theme section's body is a card too. Each event names its action
//! (`add_pack`, `remove_pack`, `use_mine`, `make_current`, `follow_builtin`, `keep_mine`,
//! `theme`, `theme_update`, `open_pack`, `open_theme`); its context carries the kind and
//! namespace, which the session checks again. A library behind the pack's built-in
//! (t-2162) shows `follow_builtin` and `keep_mine` first, and no `use_mine` until answered.
//! `open_pack` and `open_theme` are no session actions: the interface opens the tab.
//! A pinned pack or theme with a use guide shows it folded and read-only (plain text, clipped,
//! with its origin); one awaiting approval shows its edit guide too, since `approve_guides`,
//! from the button of a received guide not yet approved, approves both.
//! A received version the library lacks and may take offers `add_to_library` (context `id`,
//! `version`), which installs it without approving its guides; a pack the library does not
//! know yet shows that action in place of `open_pack`, whose tab would be refused; a blocked
//! one shows neither, nor does a received theme the library lacks show `open_theme`.

use oku_slides_a2ui::{Action, ChoiceOption, Component, ComponentKind, Dynamic, TextVariant, Tone};
use oku_slides_core::{GuideKind, Namespace, PackKind, PackVersion};
use oku_slides_i18n::{Localize, Localizer};
use serde_json::{Map, Value, json};
use uuid::Uuid;

use crate::agent::Surface;
use crate::agent::bounds::clip;
use crate::agent::forms::{Place, lit, surface};
use crate::deck_packs::{DeckPacksView, Drift, PinnedPackView, ThemeSectionView};
use crate::deck_packs_guide::PinnedGuideView;
use crate::guide_approvals::VersionRef;
use crate::theme_picker::picked_theme;
use crate::{Result, Session};

/// Surface du panneau des packs du deck.
pub const HOST_PACKS: &str = "host-packs";

/// Chiffres hexadécimaux montrés d'une version.
const SHORT_VERSION: usize = 7;

/// Une action du panneau des packs.
#[derive(Debug, Clone, PartialEq)]
pub enum PacksEvent {
    /// Ajouter la version courante d'un pack de la bibliothèque.
    AddPack {
        /// Kind of pack: elements or layouts.
        kind: PackKind,
        /// Namespace of the pack in the library.
        namespace: Namespace,
    },
    /// Retirer un pack du deck.
    RemovePack {
        /// Kind of pack: elements or layouts.
        kind: PackKind,
        /// Namespace of the pack the deck pins.
        namespace: Namespace,
    },
    /// Passer le deck à ma version.
    UseMine {
        /// Kind of pack: elements or layouts.
        kind: PackKind,
        /// Namespace of the pack the deck pins.
        namespace: Namespace,
    },
    /// Faire de la version du deck ma version courante.
    MakeCurrent {
        /// Kind of pack: elements or layouts.
        kind: PackKind,
        /// Namespace of the pack the deck pins.
        namespace: Namespace,
    },
    /// Choisir le thème du deck.
    Theme {
        /// Namespace of the chosen theme.
        theme: Namespace,
    },
    /// Passer le deck à ma version de son thème.
    ThemeUpdate,
    /// The library's current version of a pinned built-in pack becomes its newer built-in.
    FollowBuiltin {
        /// Kind of pack: elements or layouts.
        kind: PackKind,
        /// Namespace of the pack the deck pins.
        namespace: Namespace,
    },
    /// The library keeps its version of a pinned built-in pack until the next built-in.
    KeepMine {
        /// Kind of pack: elements or layouts.
        kind: PackKind,
        /// Namespace of the pack the deck pins.
        namespace: Namespace,
    },
    /// The library's current version of the deck's theme becomes its newer built-in (t-2170).
    ThemeFollowBuiltin,
    /// The library keeps its version of the deck's theme until the next built-in (t-2170).
    ThemeKeepMine,
    /// Approve the guides of a received version the deck pins.
    ApproveGuides {
        /// Id of the pack or theme.
        id: Uuid,
        /// The pinned version.
        version: PackVersion,
    },
    /// Add a received version the deck pins to the user's library.
    AddToLibrary {
        /// Id of the pack or theme.
        id: Uuid,
        /// The pinned version.
        version: PackVersion,
    },
}

/// Le nom d'une sorte dans les ids et les contextes.
fn kind_name(kind: PackKind) -> &'static str {
    kind.files_dir()
}

/// La sorte nommée `name` dans un contexte ; `None` pour un autre nom.
fn kind_of(name: &str) -> Option<PackKind> {
    PackKind::ALL.into_iter().find(|k| kind_name(*k) == name)
}

/// L'action du panneau que décrivent un évènement et son contexte ; `None` si mal formée.
#[must_use]
pub fn packs_event(name: &str, context: &Map<String, Value>) -> Option<PacksEvent> {
    let pack = || -> Option<(PackKind, Namespace)> {
        let kind = context.get("kind").and_then(Value::as_str).and_then(kind_of)?;
        let namespace = context.get("namespace").and_then(Value::as_str).and_then(Namespace::parse)?;
        Some((kind, namespace))
    };
    let version = || -> Option<(Uuid, PackVersion)> {
        let id = context.get("id").and_then(Value::as_str).and_then(|s| Uuid::parse_str(s).ok())?;
        let version = context.get("version").and_then(Value::as_str).and_then(PackVersion::from_hex)?;
        Some((id, version))
    };
    match name {
        "add_pack" => pack().map(|(kind, namespace)| PacksEvent::AddPack { kind, namespace }),
        "remove_pack" => pack().map(|(kind, namespace)| PacksEvent::RemovePack { kind, namespace }),
        "use_mine" => pack().map(|(kind, namespace)| PacksEvent::UseMine { kind, namespace }),
        "make_current" => pack().map(|(kind, namespace)| PacksEvent::MakeCurrent { kind, namespace }),
        "follow_builtin" => pack().map(|(kind, namespace)| PacksEvent::FollowBuiltin { kind, namespace }),
        "keep_mine" => pack().map(|(kind, namespace)| PacksEvent::KeepMine { kind, namespace }),
        "theme" => picked_theme(context).map(|theme| PacksEvent::Theme { theme }),
        "theme_update" => Some(PacksEvent::ThemeUpdate),
        "theme_follow_builtin" => Some(PacksEvent::ThemeFollowBuiltin),
        "theme_keep_mine" => Some(PacksEvent::ThemeKeepMine),
        "approve_guides" => version().map(|(id, version)| PacksEvent::ApproveGuides { id, version }),
        "add_to_library" => version().map(|(id, version)| PacksEvent::AddToLibrary { id, version }),
        _ => None,
    }
}

/// An update the packs panel offers on a pinned pack, as its buttons do.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum PackUpdate {
    /// Move the deck to my current version ("Use mine").
    UseMine,
    /// Make the deck's version my current one ("Make current").
    MakeCurrent,
    /// Make the newer built-in my current version ("Take the built-in").
    FollowBuiltin,
    /// Keep my version until the next built-in ("Keep mine").
    KeepMine,
}

/// Does the panel show the `action` button on pack `p`?
fn offers(p: &PinnedPackView, action: PackUpdate) -> bool {
    match action {
        // A deck-only pack has no relation: no version buttons. While the library is
        // behind its built-in, its answer comes first (t-2162).
        PackUpdate::UseMine => p.drift.is_some() && !p.builtin_newer,
        PackUpdate::MakeCurrent => p.drift.is_some() && p.library_has_pinned && !p.builtin,
        // The library, not the deck, is behind: offered whether the deck drifts or not.
        PackUpdate::FollowBuiltin | PackUpdate::KeepMine => p.builtin_newer,
    }
}

/// The panel's event for `action` on pinned pack `pack`, as its button sends it.
///
/// `pack` is the namespace the deck pins it under, or its id. `None` when no card of
/// `view` shows that button: no such pack, or no such update offered.
#[must_use]
pub fn packs_event_for(view: &DeckPacksView, pack: &str, action: PackUpdate) -> Option<PacksEvent> {
    let named = |p: &&PinnedPackView| p.namespace.as_str() == pack || p.id.to_string() == pack;
    let p = view.layouts.iter().chain(&view.widgets).filter(named).find(|p| offers(p, action))?;
    let (kind, namespace) = (p.kind, p.namespace.clone());
    Some(match action {
        PackUpdate::UseMine => PacksEvent::UseMine { kind, namespace },
        PackUpdate::MakeCurrent => PacksEvent::MakeCurrent { kind, namespace },
        PackUpdate::FollowBuiltin => PacksEvent::FollowBuiltin { kind, namespace },
        PackUpdate::KeepMine => PacksEvent::KeepMine { kind, namespace },
    })
}

/// L'évènement `name` sur le pack `p`.
fn pack_action(name: &str, p: &PinnedPackView) -> Action {
    Action::event(name, [("kind", lit(json!(kind_name(p.kind)))), ("namespace", lit(json!(p.namespace.as_str())))])
}

/// The `add_to_library` event for version `version` (hexadecimal) of pack or theme `id`.
fn add_action(id: Uuid, version: &str) -> Action {
    Action::event("add_to_library", [("id", lit(json!(id.to_string()))), ("version", lit(json!(version)))])
}

/// The `open_pack` event for pack `p`.
fn open_action(p: &PinnedPackView) -> Action {
    Action::event("open_pack", [("pack", lit(json!(p.id.to_string())))])
}

/// Les composants d'une surface en construction.
#[derive(Default)]
struct Builder {
    components: Vec<Component>,
}

impl Builder {
    /// Ajoute `c` ; son id.
    fn push(&mut self, c: Component) -> String {
        let id = c.id.clone();
        self.components.push(c);
        id
    }

    /// The folded guides of a pinned version, their ids starting with `prefix`, then its approval button if awaited.
    ///
    /// The use guide folds under `{prefix}guide`, an awaited edit guide under `{prefix}guide-edit`.
    /// The text is untrusted: a plain text component, clipped to what the agent would get.
    /// Returns the ids to add to the card's body.
    fn guide(&mut self, prefix: &str, g: &PinnedGuideView, l: &Localizer) -> Vec<String> {
        let mut ids = Vec::new();
        for (which, text) in &g.texts {
            let (fold, key) = match which {
                GuideKind::Use => (format!("{prefix}guide"), "deck-packs-guide"),
                GuideKind::Edit => (format!("{prefix}guide-edit"), "deck-packs-guide-edit"),
            };
            let summary = l.tr_with(key, &[("origin", g.origin.as_str().into())]);
            let child = format!("{fold}-text");
            let shown = Component::text(child.as_str(), clip(text.trim(), g.max_chars), Some(TextVariant::Caption));
            self.push(shown);
            let disclosure = ComponentKind::Disclosure { summary: Dynamic::Literal(summary), child, open: None };
            ids.push(self.push(Component::new(fold, disclosure)));
        }
        if g.awaiting {
            let action = Action::event(
                "approve_guides",
                [("id", lit(json!(g.id.to_string()))), ("version", lit(json!(g.version.hex())))],
            );
            let approve =
                Component::button(format!("{prefix}guide-approve"), l.tr("deck-packs-guide-approve"), true, action);
            ids.push(self.push(approve));
        }
        ids
    }

    /// La carte du pack `p` ; son id.
    ///
    /// Ids `{sorte}/{espace}` et `{sorte}/{espace}/{partie}` : un espace de noms n'a jamais
    /// de `/`, et les ids fixes du panneau n'en ont pas, donc aucun id ne se répète.
    fn card(&mut self, p: &PinnedPackView, l: &Localizer) -> String {
        let id = format!("{}/{}", kind_name(p.kind), p.namespace);
        let sub = |part: &str| format!("{id}/{part}");
        let short: String = p.version.chars().take(SHORT_VERSION).collect();
        let name = self.push(Component::text(sub("name"), p.name.clone(), Some(TextVariant::Body)));
        let badge = ComponentKind::Badge { text: Dynamic::Literal(short), tone: None::<Tone> };
        let version = self.push(Component::new(sub("version"), badge));
        let head = self.push(Component::row(sub("head"), &[&name, &version]));
        let ns = self.push(Component::text(sub("ns"), p.namespace.to_string(), Some(TextVariant::Caption)));
        let mut body = vec![head, ns];
        // Un pack du deck seul n'a pas de relation (`pin_relation`) : ni ligne, ni boutons de version.
        let drift = p.drift;
        if let Some(r) = drift {
            let key = match r {
                Drift::Older => "packs-relation-older",
                Drift::Newer => "packs-relation-newer",
                Drift::Parallel => "packs-relation-parallel",
            };
            body.push(self.push(Component::text(sub("relation"), l.tr(key), Some(TextVariant::Note))));
        }
        // The library holds an older built-in, or a fork of one: it may follow the new one (t-2162).
        let mut actions = Vec::new();
        if offers(p, PackUpdate::FollowBuiltin) {
            body.push(self.push(Component::text(
                sub("builtin-newer"),
                l.tr("packs-builtin-newer"),
                Some(TextVariant::Note),
            )));
            let follow = Component::button(
                sub("follow-builtin"),
                l.tr("packs-follow-builtin"),
                true,
                pack_action("follow_builtin", p),
            );
            actions.push(self.push(follow));
        }
        if offers(p, PackUpdate::KeepMine) {
            let keep = Component::button(sub("keep-mine"), l.tr("packs-keep-mine"), false, pack_action("keep_mine", p));
            actions.push(self.push(keep));
        }
        // A drifted pack opens the library's current version, not the pin: the button says so (t-1252).
        let open_key = if drift.is_some() { "packs-pack-open-mine" } else { "packs-pack-open" };
        let open = Component::button(sub("open"), l.tr(open_key), false, open_action(p));
        if let Some(g) = &p.guide {
            body.extend(self.guide(&format!("{id}/"), g, l));
        }
        if let Some(r) = &p.installable {
            let action = add_action(r.id, r.version.hex());
            actions.push(self.push(Component::button(
                sub("add-to-library"),
                l.tr("packs-add-to-library"),
                true,
                action,
            )));
        }
        // A pack the library does not know yet opens no tab (`PackNotInstalled`): it is added first.
        if p.openable && (p.installable.is_none() || drift.is_some()) {
            actions.push(self.push(open));
        }
        if offers(p, PackUpdate::UseMine) {
            let action = pack_action("use_mine", p);
            actions.push(self.push(Component::button(sub("use-mine"), l.tr("packs-use-mine"), true, action)));
        }
        if offers(p, PackUpdate::MakeCurrent) {
            let action = pack_action("make_current", p);
            let label = l.tr("packs-make-current");
            actions.push(self.push(Component::button(sub("make-current"), label, false, action)));
        }
        match &p.remove_refusal {
            None => {
                let remove =
                    Component::button_builder(sub("remove"), l.tr("packs-remove"), pack_action("remove_pack", p));
                actions.push(self.push(remove.danger(true).build()));
            }
            Some(refusal) => {
                let text = refusal.localize(l);
                body.push(self.push(Component::text(sub("refusal"), text, Some(TextVariant::Caption))));
            }
        }
        if !actions.is_empty() {
            let refs: Vec<&str> = actions.iter().map(String::as_str).collect();
            body.push(self.push(Component::row(sub("actions"), &refs)));
        }
        let refs: Vec<&str> = body.iter().map(String::as_str).collect();
        let column = self.push(Component::column(sub("body"), &refs));
        self.push(Component::card(&id, &column))
    }

    /// La section des packs de sorte `kind` : titre, cartes, puis l'ajout depuis la bibliothèque.
    fn section(&mut self, kind: PackKind, view: &DeckPacksView, l: &Localizer) -> String {
        let id = kind_name(kind);
        let (packs, key) = match kind {
            PackKind::Layouts => (&view.layouts, "packs-section-layouts"),
            PackKind::Widgets => (&view.widgets, "packs-section-widgets"),
        };
        let mut children = vec![self.push(Component::text(format!("{id}-title"), l.tr(key), Some(TextVariant::Body)))];
        children.extend(packs.iter().map(|p| self.card(p, l)));
        if let Some(addable) = view.addable.get(&kind).filter(|a| !a.is_empty()) {
            let options = addable
                .iter()
                .map(|(ns, name)| ChoiceOption { id: ns.to_string(), label: name.clone(), hint: None })
                .collect();
            let path = format!("/add/{id}");
            let action =
                Action::event("add_pack", [("kind", lit(json!(id))), ("namespace", Dynamic::path(path.as_str()))]);
            let select = ComponentKind::Select {
                label: Dynamic::Literal(l.tr("packs-add")),
                help: None,
                value: Dynamic::path(path.as_str()),
                options,
                action: Some(action),
            };
            children.push(self.push(Component::new(format!("{id}-add"), select)));
        }
        let refs: Vec<&str> = children.iter().map(String::as_str).collect();
        self.push(Component::column(id, &refs))
    }

    /// The theme section: a title, then a card like the packs' one.
    ///
    /// The card holds name, parents, overrides, guide, choice, then its buttons in a row.
    fn theme(&mut self, t: &ThemeSectionView, l: &Localizer) -> String {
        let title = self.push(Component::text("theme-title", l.tr("packs-section-theme"), Some(TextVariant::Body)));
        let mut children = vec![self.push(Component::text("theme-name", t.name.clone(), Some(TextVariant::Body)))];
        if !t.extends.is_empty() {
            children.push(self.push(Component::text(
                "theme-extends",
                t.extends.join(", "),
                Some(TextVariant::Caption),
            )));
        }
        let overrides = l.tr_with("packs-theme-overrides", &[("count", t.overrides.into())]);
        children.push(self.push(Component::text("theme-overrides", overrides, Some(TextVariant::Caption))));
        if let Some(g) = &t.guide {
            children.extend(self.guide("theme-", g, l));
        }
        let options = t
            .choices
            .iter()
            .map(|(ns, name)| ChoiceOption { id: ns.to_string(), label: name.clone(), hint: None })
            .collect();
        let pick = ComponentKind::Select {
            label: Dynamic::Literal(l.tr("packs-theme-pick")),
            help: None,
            value: Dynamic::path("/theme"),
            options,
            action: Some(Action::event("theme", [("theme", Dynamic::path("/theme"))])),
        };
        children.push(self.push(Component::new("theme-pick", pick)));
        // The buttons go in a row, as on a pack card.
        let mut actions = Vec::new();
        // The theme library holds an older built-in, or a fork of one (t-2170): as on a pack card.
        if t.builtin_newer {
            let note = l.tr("packs-theme-builtin-newer");
            children.push(self.push(Component::text("theme-builtin-newer", note, Some(TextVariant::Note))));
            let follow = Action::named("theme_follow_builtin");
            actions.push(self.push(Component::button(
                "theme-follow-builtin",
                l.tr("packs-follow-builtin"),
                true,
                follow,
            )));
            let keep = Action::named("theme_keep_mine");
            actions.push(self.push(Component::button("theme-keep-mine", l.tr("packs-keep-mine"), false, keep)));
        }
        if let Some(id) = t.id {
            let action = Action::event("open_theme", [("theme", lit(json!(id.to_string())))]);
            actions.push(self.push(Component::button("theme-open", l.tr("packs-theme-open"), false, action)));
        }
        if let Some(r) = &t.installable {
            let action = add_action(r.id, r.version.hex());
            actions.push(self.push(Component::button(
                "theme-add-to-library",
                l.tr("packs-add-to-library"),
                true,
                action,
            )));
        }
        // While the library is behind its built-in, its answer comes first (t-2162).
        if t.outdated && !t.builtin_newer {
            let update = Component::button("theme-update", l.tr("packs-use-mine"), true, Action::named("theme_update"));
            actions.push(self.push(update));
        }
        if !actions.is_empty() {
            let refs: Vec<&str> = actions.iter().map(String::as_str).collect();
            children.push(self.push(Component::row("theme-actions", &refs)));
        }
        let refs: Vec<&str> = children.iter().map(String::as_str).collect();
        let body = self.push(Component::column("theme-body", &refs));
        let card = self.push(Component::card("theme-card", &body));
        self.push(Component::column("theme", &[&title, &card]))
    }
}

/// La surface du panneau, traduite par `l` (celui de l'hôte, à chaque usage).
///
/// Son modèle porte le thème actif (`/theme`), valeur du choix du thème.
pub fn deck_packs_panel(view: &DeckPacksView, l: &Localizer) -> Surface {
    let mut b = Builder::default();
    b.push(Component::text("title", l.tr("packs-title"), Some(TextVariant::H4)));
    b.section(PackKind::Layouts, view, l);
    b.section(PackKind::Widgets, view, l);
    b.theme(&view.theme, l);
    let root = Component::column("root", &["title", "layouts", "widgets", "theme"]);
    let components = std::iter::once(root).chain(b.components).collect();
    surface(HOST_PACKS, Place::Popover, None, components, json!({ "theme": view.theme.active.as_str() }))
}

impl Session {
    /// Applies an action of the panel.
    ///
    /// # Errors
    ///
    /// Fails like the applied action (add, remove, version, theme): see each one.
    pub fn packs_action(&mut self, event: PacksEvent) -> Result<()> {
        match event {
            PacksEvent::AddPack { kind, namespace } => match self.deck_only_choice(kind, &namespace) {
                Some(choice) => self.pin_deck_only(kind, choice),
                None => self.add_library_pack(kind, &namespace),
            },
            PacksEvent::RemovePack { kind, namespace } => self.remove_deck_pack(kind, &namespace),
            PacksEvent::UseMine { kind, namespace } => self.pack_use_mine(kind, &namespace),
            PacksEvent::MakeCurrent { kind, namespace } => self.pack_make_current(kind, &namespace),
            PacksEvent::FollowBuiltin { kind, namespace } => self.pack_follow_builtin(kind, &namespace),
            PacksEvent::KeepMine { kind, namespace } => self.pack_keep_mine(kind, &namespace),
            PacksEvent::Theme { theme } => self.pick_theme(&theme),
            PacksEvent::ThemeUpdate => self.update_deck_theme(),
            PacksEvent::ThemeFollowBuiltin => self.theme_follow_builtin(),
            PacksEvent::ThemeKeepMine => self.theme_keep_mine(),
            PacksEvent::ApproveGuides { id, version } => self.approve_pinned_guides(id, version),
            PacksEvent::AddToLibrary { id, version } => self.install_received(&[VersionRef { id, version }]),
        }
    }
}

#[cfg(test)]
#[path = "deck_packs_panel_tests.rs"]
mod deck_packs_panel_tests;
