//! Registre de base pour les tests d'intégration du cœur
//! (`fixtures/widgets/builtin-registry.json`). Copie de `src/test_registry.rs`,
//! que les tests d'intégration ne voient pas (code `#[cfg(test)]`).
//!
//! Chaque binaire de test n'en utilise qu'une partie.
#![allow(dead_code)]

use oku_slides_core::WidgetRegistry;

/// La sonde du fichier des packs intégrés, plus le pack de test `test` : son widget d'élément
/// `frame-box` a un slot libre `children` (cadres sous un élément).
fn probe() -> serde_json::Value {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../fixtures/widgets/builtin-registry.json");
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{path} : {e}"));
    let mut probe: serde_json::Value = serde_json::from_str(&text).unwrap_or_else(|e| panic!("{path} : {e}"));
    let widget = serde_json::json!({
        "name": "frame-box",
        "category": "element",
        "params": [{ "name": "children", "type": "slot", "mode": "free" }]
    });
    let Some(packs) = probe["packs"].as_array_mut() else { panic!("sonde : packs attendu") };
    packs.push(serde_json::json!({ "namespace": "test", "kind": "widgets", "widgets": [widget] }));
    probe
}

/// Le kind du widget `frame-box` du pack de test.
pub const FRAME_BOX_KIND: &str = "test/frame-box";

pub fn registry() -> WidgetRegistry {
    WidgetRegistry::from_probe(probe()).unwrap_or_else(|e| panic!("sonde : {e}"))
}

/// Le registre intégré, partagé comme le prennent le replica et les sources.
pub fn shared() -> std::sync::Arc<WidgetRegistry> {
    std::sync::Arc::new(registry())
}

/// Le registre intégré, plus les widgets de liste du pack `test-el` : `liste` (une liste `etapes`
/// aux colonnes `date` et `texte` `plain`, `note` `rich`), `jalons` (the same plus a nested list
/// `sous`, so it stays inline), `bornes` (une liste
/// bornée de 1 à 2 items), `plan` (étapes `titre`, à liste imbriquée `taches` de 3 items
/// au plus, colonne `texte`).
pub fn list_registry() -> WidgetRegistry {
    let mut probe = probe();
    let widgets = serde_json::json!([{
        "name": "liste",
        "category": "element",
        "params": [{
            "name": "etapes",
            "type": "list",
            "item": [
                { "name": "date", "type": "plain" },
                { "name": "texte", "type": "plain", "default": "Nouvelle étape" },
                { "name": "note", "type": "rich" }
            ],
            "default": [{ "date": "2019" }]
        }]
    }, {
        "name": "jalons",
        "category": "element",
        "params": [{
            "name": "etapes",
            "type": "list",
            "item": [
                { "name": "date", "type": "plain" },
                { "name": "texte", "type": "plain", "default": "Nouvelle étape" },
                { "name": "note", "type": "rich" },
                { "name": "sous", "type": "list", "item": [{ "name": "t", "type": "plain" }] }
            ],
            "default": [{ "date": "2019" }]
        }]
    }, {
        "name": "bornes",
        "category": "element",
        "params": [{ "name": "bornee", "type": "list", "min": 1, "max": 2, "item": [{ "name": "t", "type": "plain" }] }]
    }, {
        "name": "plan",
        "category": "element",
        "params": [{
            "name": "etapes",
            "type": "list",
            "item": [
                { "name": "titre", "type": "plain" },
                { "name": "taches", "type": "list", "max": 3, "item": [{ "name": "texte", "type": "plain", "default": "Tâche" }],
                  "default": [{ "texte": "Première" }] }
            ],
            "default": [{ "titre": "Lancement", "taches": [{ "texte": "Cadrer" }] }]
        }]
    }]);
    let Some(packs) = probe["packs"].as_array_mut() else { panic!("sonde : packs attendu") };
    packs.push(serde_json::json!({ "namespace": "test-el", "kind": "widgets", "widgets": widgets }));
    let probe = serde_json::from_value(probe).unwrap_or_else(|e| panic!("sonde : {e}"));
    WidgetRegistry::from_probe(probe).unwrap_or_else(|e| panic!("sonde : {e}"))
}

/// The built-in registry plus `test-fig/kpi`: an element whose `value` is a key figure
/// (`plain(figure: true)`), with a plain `label`; and `test-fig/kpis`, whose `figures` list
/// has the same two columns; and `test-fig-slide/kpi-slide`, a slide whose `value` is a key figure.
pub fn kpi_registry() -> WidgetRegistry {
    let mut probe = probe();
    let columns =
        serde_json::json!([{ "name": "value", "type": "plain", "figure": true }, { "name": "label", "type": "plain" }]);
    let widgets = serde_json::json!([
        { "name": "kpi", "category": "element", "params": columns },
        { "name": "kpis", "category": "element", "params": [{ "name": "figures", "type": "list", "item": columns }] }
    ]);
    let Some(packs) = probe["packs"].as_array_mut() else { panic!("sonde : packs attendu") };
    packs.push(serde_json::json!({ "namespace": "test-fig", "kind": "widgets", "widgets": widgets }));
    let slide = serde_json::json!([
        { "name": "kpi-slide", "category": "slide", "params": [{ "name": "value", "type": "plain", "figure": true }] }
    ]);
    packs.push(serde_json::json!({ "namespace": "test-fig-slide", "kind": "layouts", "widgets": slide }));
    WidgetRegistry::from_probe(probe).unwrap_or_else(|e| panic!("sonde : {e}"))
}

/// One slide `s` and the deck data `d`: columns `c1` Month, `c2` Sales, `c3` Goal; two rows.
pub fn data_deck() -> oku_slides_core::Deck {
    let mut deck = oku_slides_core::Deck::from_json(r#"{"slides":[{"id":"s","kind":"essentiel/content"}]}"#)
        .unwrap_or_else(|e| panic!("{e}"));
    let add: oku_slides_core::Op = serde_json::from_value(serde_json::json!({
        "op": "add_data", "id": "d", "name": "sales", "table": {
            "generation": "g1",
            "columns": [{ "id": "c1", "name": "Month" }, { "id": "c2", "name": "Sales" }, { "id": "c3", "name": "Goal" }],
            "rows": [{ "id": "r1", "cells": ["Jan", 10.0, 12.0] }, { "id": "r2", "cells": ["Feb", 14.0, 12.0] }]
        }
    }))
    .unwrap_or_else(|e| panic!("{e}"));
    add.apply(&mut deck, &registry()).unwrap_or_else(|e| panic!("{e}"));
    deck
}
