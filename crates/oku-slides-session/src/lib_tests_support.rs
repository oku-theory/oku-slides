//! Sessions de test sur un dossier de données neuf, partagées par
//! `lib_tests.rs` et `fields_tests.rs`.

use std::path::{Path, PathBuf};

use oku_slides_core::Deck;

use crate::{Fonts, Platform, Session, Settings};

/// Un dossier neuf, supprimé à la fin du test.
pub(crate) struct Data(pub(crate) PathBuf);

impl Drop for Data {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).ok();
    }
}

pub(crate) fn data_dir() -> Data {
    Data(crate::test_support::fresh_dir("oku-slides-lib-").keep())
}

pub(crate) fn session_in(data: &Path) -> Session {
    let mut settings = Settings::defaults().unwrap();
    settings.paths.data = Some(data.to_owned());
    // Jamais dans le vrai dossier Documents : les decks sans fichier restent ici.
    settings.paths.decks = settings.paths.data.as_ref().map(|d| d.join("decks"));
    settings.i18n.locale = Some("fr".into());
    Session::new(Fonts::default(), &Platform::with_settings(settings).unwrap()).unwrap()
}

pub(crate) fn fixture_path() -> PathBuf {
    PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../../fixtures/roadmap.json"))
}

pub(crate) fn session_with_fixture() -> Session {
    let mut s = session_in(&data_dir().0);
    s.open(&fixture_path()).unwrap();
    s
}

/// The fixture's deck with its slides replaced by `n` blank slides `s0`…: a long deck.
pub(crate) fn session_with_blank_slides(n: usize) -> Session {
    let mut s = session_with_fixture();
    let slides: Vec<_> =
        (0..n).map(|i| serde_json::json!({ "id": format!("s{i}"), "kind": "essentiel/blank" })).collect();
    let blank = Deck::from_json(&serde_json::json!({ "slides": slides }).to_string()).unwrap();
    let mut deck = s.deck().clone();
    deck.slides = blank.slides;
    s.doc.sources.apply(deck, "long", None).unwrap();
    s
}

/// Un élément `deck/frise` (widget du pack du deck des tests, id `fr`) aux items par défaut
/// `d0`…`d3`, ajouté aux blocs de `s-constat`.
fn add_frise() -> oku_slides_core::Op {
    serde_json::from_value(serde_json::json!({
        "op": "add_element",
        "slot": { "owner": { "slide": "s-constat" }, "param": "blocks" },
        "defaults": true,
        "element": { "id": "fr", "kind": "deck/frise" }
    }))
    .unwrap()
}

/// Le fixture, avec le widget de pack `frise` des tests et un élément `fr` sur `s-constat`.
pub(crate) fn session_with_frise() -> Session {
    let mut s = session_with_fixture();
    crate::test_support::set_frise_widget(&mut s);
    add_frise_to(&mut s);
    s
}

/// The fixture with the `frise` element `fr` bound to the data `d7` (`c1` `date`, `c2`
/// `texte`, `c3` `extra`, unmapped; rows `r1`, `r2`).
pub(crate) fn session_with_bound_frise() -> Session {
    let mut s = session_with_frise();
    let table = serde_json::json!({ "generation": "g1",
        "columns": [{ "id": "c1", "name": "date" }, { "id": "c2", "name": "texte" }, { "id": "c3", "name": "extra" }],
        "rows": [{ "id": "r1", "cells": ["2019", "Création", "a"] }, { "id": "r2", "cells": ["2021", "Client", "b"] }] });
    let ops = [
        serde_json::json!({ "op": "add_data", "id": "d7", "name": "steps", "table": table }),
        serde_json::json!({ "op": "bind_data", "target": { "slide": "s-constat", "element": "fr" },
            "param": "etapes", "data": "d7" }),
    ];
    let ops = ops.into_iter().map(|o| serde_json::from_value(o).unwrap()).collect();
    s.apply("bind", ops, None).unwrap_or_else(|e| panic!("bind: {}", e.one_line()));
    s
}

/// Ajoute l'élément `fr` (widget `frise`) sur `s-constat`.
pub(crate) fn add_frise_to(s: &mut Session) {
    s.apply("frise", vec![add_frise()], None).unwrap();
}

/// Le fixture, avec le widget de pack `plan` des tests et un élément `pl` sur `s-constat`,
/// amorcé de son défaut : étapes `d0` (tâches `d0`, `d1`) et `d1` (tâche `d0`).
pub(crate) fn session_with_plan() -> Session {
    let mut s = session_with_fixture();
    crate::test_support::set_plan_widget(&mut s);
    let add = serde_json::from_value(serde_json::json!({
        "op": "add_element",
        "slot": { "owner": { "slide": "s-constat" }, "param": "blocks" },
        "defaults": true,
        "element": { "id": "pl", "kind": "deck/plan" }
    }))
    .unwrap();
    s.apply("plan", vec![add], None).unwrap();
    s
}
