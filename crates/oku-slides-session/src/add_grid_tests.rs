use oku_slides_core::kinds;
use serde_json::{Value, json};
use speculoos::prelude::*;
use uuid::Uuid;

use super::ElementSeed;
use crate::Session;
use crate::pack::{ESSENTIEL_PACK, PackManifest};
use crate::test_support::{add_pack, add_version, manifest_ns, rename_title, session, session_in_locale};

/// Un widget `badge` au paramètre `label` en texte simple.
const BADGE: &str = r#"#import "/oku-slides/lib.typ": widget, field, params as p
#let widget = widget("badge", params: (label: p.plain()),
  (args, ctx) => field(ctx, "label", args.label))
"#;

/// Une session dont le deck épingle le pack de widgets `namespace` de la bibliothèque, au widget `badge`
/// (`label: p.plain()`) et à la valeur d'exemple `example` de `widget`.
fn session_with_widget_pack_example(namespace: &str, widget: &str, example: Value) -> Session {
    let mut s = session();
    let mut m = manifest_ns(Uuid::new_v4(), namespace, &["base"]);
    let file = oku_slides_core::WidgetFile::parse(widget).unwrap();
    m.examples.insert(file, serde_json::from_value(example).unwrap());
    let pin = add_version(&s.library, &m, &[(widget, BADGE)]);
    s.apply("Pack", vec![add_pack(&m, &pin)], None).unwrap_or_else(|e| panic!("pack : {}", e.one_line()));
    s
}

/// A `badge` widget whose label and description are written per language.
const LOCALIZED_BADGE: &str = r#"#import "/oku-slides/lib.typ": widget, field, params as p
#let widget = widget("badge", label: (en: "Badge", fr: "Pastille"),
  description: (en: "A short label", fr: "Une courte étiquette"),
  params: (label: p.plain()), (args, ctx) => field(ctx, "label", args.label))
"#;

/// The add grid card of `acme/badge` (written as `LOCALIZED_BADGE`) in a session in `locale`.
fn localized_badge_card(locale: &str) -> super::AddWidget {
    let mut s = crate::test_support::session_in_locale(locale);
    let m = manifest_ns(Uuid::new_v4(), "acme", &["base"]);
    let pin = add_version(&s.library, &m, &[("badge", LOCALIZED_BADGE)]);
    s.apply("Pack", vec![add_pack(&m, &pin)], None).unwrap_or_else(|e| panic!("pack : {}", e.one_line()));
    s.add_packs().into_iter().flat_map(|p| p.widgets).find(|w| w.name == "acme/badge").unwrap()
}

#[rstest::rstest]
#[case::french("fr", "Pastille", "Une courte étiquette")]
#[case::english("en", "Badge", "A short label")]
#[case::other_language_falls_back_to_english("de", "Badge", "A short label")]
fn add_packs_localized_label_and_description_follow_the_locale(
    #[case] locale: &str,
    #[case] label: &str,
    #[case] description: &str,
) {
    let card = localized_badge_card(locale);
    assert_that!((card.label.as_str(), card.description.as_deref())).is_equal_to((label, Some(description)));
}

/// Saves Essentiel as a copy named `name` from a pack tab on `data`.
///
/// Returns the copy's manifest.
fn save_builtin_layouts_as_copy(data: &std::path::Path, name: &str) -> PackManifest {
    let mut s = crate::test_support_packs::pack_tab_of(data, ESSENTIEL_PACK);
    s.apply("Nom", vec![rename_title(name)], None).unwrap();
    let saved = s.save_pack(true).unwrap();
    let files = s.doc.sources.packs.get(&saved).unwrap_or_else(|| panic!("copie embarquée"));
    PackManifest::from_files(files).unwrap()
}

/// Le départ que la grille d'ajout (`add_packs`) offre pour le widget `kind` ; `None` s'il n'y est pas.
fn seed_of(s: &Session, kind: &str) -> Option<ElementSeed> {
    s.add_packs().into_iter().flat_map(|p| p.widgets).find(|w| w.name == kind).map(|w| w.seed)
}

#[test]
fn add_packs_shape_seed_has_the_manifest_style() {
    let s = session();
    let seed = seed_of(&s, kinds::base::SHAPE).unwrap();
    assert_that!(serde_json::to_value(seed.style).unwrap()).is_equal_to(json!({"fill": "surface", "radius": "md"}));
}

#[test]
fn add_packs_card_seed_title_is_french_in_french() {
    let s = session_in_locale("fr");
    let seed = seed_of(&s, kinds::base::CARD).unwrap();
    assert_that!(seed.params["title"].as_str()).is_equal_to(Some("Titre de la carte"));
}

#[test]
fn add_packs_text_seed_body_is_english_in_english() {
    let s = session_in_locale("en");
    let seed = seed_of(&s, kinds::base::TEXT).unwrap();
    assert_that!(seed.params["body"][0]["runs"][0]["t"].as_str()).is_equal_to(Some("New text"));
}

#[test]
fn add_packs_section_carries_the_pinned_version() {
    let s = session_with_widget_pack_example("acme", "badge", json!({}));
    let pinned =
        s.doc.sources.deck().widgets.iter().find(|(ns, _)| ns.as_str() == "acme").map(|(_, p)| p.version.clone());
    let section = s.add_packs().into_iter().find(|p| p.namespace == "acme").map(|p| p.version);
    assert_that!(section).is_equal_to(pinned);
}

/// Previews render with every pack of the deck: pinning another one changes the fingerprint.
#[test]
fn snapshot_preview_set_changes_when_a_pack_is_pinned() {
    let before = session().snapshot().preview_set;
    let after = session_with_widget_pack_example("acme", "badge", json!({})).snapshot().preview_set;
    assert_that!(after).is_not_equal_to(before);
}

#[test]
fn snapshot_preview_set_is_stable_between_snapshots() {
    let s = session();
    assert_that!(s.snapshot().preview_set).is_equal_to(s.snapshot().preview_set);
}

#[test]
fn add_packs_layout_kind_is_not_offered() {
    let s = session();
    assert_that!(seed_of(&s, kinds::essentiel::CONTENT)).is_none();
}

#[test]
fn add_packs_seed_drops_a_value_the_schema_rejects() {
    let s = session_with_widget_pack_example("acme", "badge", json!({"label": 42}));
    assert_that!(seed_of(&s, "acme/badge").unwrap().params.contains_key("label")).is_false();
}

#[test]
fn add_packs_seed_keeps_a_value_the_schema_accepts() {
    let s = session_with_widget_pack_example("acme", "badge", json!({"label": "Neuf"}));
    assert_that!(seed_of(&s, "acme/badge").unwrap().params["label"].as_str()).is_equal_to(Some("Neuf"));
}

#[test]
fn add_packs_seed_without_style_serializes_no_style_key() {
    let s = session_with_widget_pack_example("acme", "badge", json!({"label": "Neuf"}));
    let seed = serde_json::to_value(seed_of(&s, "acme/badge").unwrap()).unwrap();
    assert_that!(seed.get("style").is_none()).is_true();
}

#[test]
fn add_packs_lists_base_with_eighteen_widgets_labelled() {
    // En anglais : les noms des widgets intégrés sont traduits.
    let s = session_in_locale("en");
    let base = s.add_packs().into_iter().find(|p| p.namespace == "base").unwrap();
    assert_that!(base.widgets).has_length(18);
    assert_that!(base.widgets.iter().find(|w| w.name == kinds::base::CARD).unwrap().label.as_str()).is_equal_to("Card");
}

#[test]
fn add_packs_describes_a_builtin_widget_in_the_user_language() {
    let s = session();
    let base = s.add_packs().into_iter().find(|p| p.namespace == "base").unwrap();
    let image = base.widgets.iter().find(|w| w.name == kinds::base::IMAGE).unwrap();
    assert_that!(image.description.as_deref()).is_equal_to(Some("Une image tirée d'un fichier"));
}

#[test]
fn add_packs_lists_a_pack_s_widgets_in_its_order() {
    let mut s = session();
    let mut m = manifest_ns(Uuid::new_v4(), "acme", &["base"]);
    m.order = ["chip", "badge"].map(|n| oku_slides_core::WidgetFile::parse(n).unwrap()).to_vec();
    let chip = BADGE.replace("badge", "chip");
    let pin = add_version(&s.library, &m, &[("badge", BADGE), ("chip", chip.as_str())]);
    s.apply("Pack", vec![add_pack(&m, &pin)], None).unwrap();
    let acme = s.add_packs().into_iter().find(|p| p.namespace == "acme").unwrap();
    let names: Vec<&str> = acme.widgets.iter().map(|w| w.name.as_str()).collect();
    assert_that!(names).is_equal_to(vec!["acme/chip", "acme/badge"]);
}

#[test]
fn add_packs_lists_a_pinned_library_pack_after_base() {
    let s = session_with_widget_pack_example("acme", "badge", json!({"label": "Neuf"}));
    let names: Vec<String> = s.add_packs().into_iter().map(|p| p.namespace).collect();
    assert_that!(names).is_equal_to(vec!["acme".to_owned(), "base".to_owned()]);
}

#[test]
fn add_packs_in_widget_pack_mode_lists_only_the_edited_pack() {
    let data = crate::test_support::fresh_dir("oku-slides-pack-tab-");
    let s = crate::test_support_packs::pack_tab_of(data.path(), crate::pack::BASE_PACK);
    let names: Vec<String> = s.add_packs().into_iter().map(|p| p.namespace).collect();
    assert_that!(names).is_equal_to(vec!["base".to_owned()]);
}

#[test]
fn free_slots_content_and_blank_accept_everything() {
    let slots = session().free_slots();
    assert_that!(slots.get(kinds::essentiel::CONTENT)).is_equal_to(Some(&None));
    assert_that!(slots.get(kinds::essentiel::BLANK)).is_equal_to(Some(&None));
    assert_that!(slots.contains_key(kinds::essentiel::TITLE)).is_false();
}

#[test]
fn saving_essentiel_as_copy_writes_plain_text_examples() {
    let data = crate::test_support::fresh_dir("oku-slides-pack-tab-");
    let copy = save_builtin_layouts_as_copy(data.path(), "Ma copie");
    assert_that!(serde_json::to_string(&copy.examples).unwrap()).does_not_contain("ftl:");
}

#[test]
fn saving_essentiel_keeps_markers_of_untouched_examples() {
    let data = crate::test_support::fresh_dir("oku-slides-pack-tab-");
    let mut s = crate::test_support_packs::pack_tab_of(data.path(), ESSENTIEL_PACK);
    let saved = s.save_pack(false).unwrap();
    let m = PackManifest::from_files(s.doc.sources.packs.get(&saved).unwrap()).unwrap();
    assert_that!(serde_json::to_string(&m.examples).unwrap()).contains("ftl:session-example-essentiel-end-text");
}

/// Le cache des départs n'accumule pas les versions : une autre version épinglée change le jeu de
/// packs, qui vide le cache (`install_widgets`).
#[test]
fn seed_cache_holds_one_entry_per_pinned_pack_across_versions() {
    let mut s = session();
    let (id, file) = (Uuid::new_v4(), oku_slides_core::WidgetFile::parse("badge").unwrap());
    for label in ["Un", "Deux"] {
        let mut m = manifest_ns(id, "acme", &["base"]);
        m.examples.insert(file.clone(), json!({ "label": label }).as_object().cloned().unwrap());
        let pin = add_version(&s.library, &m, &[("badge", BADGE)]);
        s.apply("Pack", vec![add_pack(&m, &pin)], None).unwrap_or_else(|e| panic!("pack : {}", e.one_line()));
        assert_that!(seed_of(&s, "acme/badge").map(|seed| seed.params["label"].clone()))
            .is_equal_to(Some(json!(label)));
    }
    let cached = s.seed_cache.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner).len();
    // `base` et `acme`, une langue.
    assert_that!(cached).is_equal_to(2);
}

/// The grid seeds of the current Base table and chart keep their view, which the "Which data?"
/// picker binds; only a Base pinned from before data entities seeds none (t-1943).
#[test]
fn add_packs_current_base_table_and_chart_seed_their_view() {
    let s = session();
    let views: Vec<(String, bool)> = s
        .add_packs()
        .into_iter()
        .flat_map(|p| p.widgets)
        .filter_map(|w| {
            let param = match w.name.as_str() {
                "base/table" => "data",
                "base/chart" => "option",
                _ => return None,
            };
            Some((w.name, w.seed.params.get(param).is_some_and(Value::is_object)))
        })
        .collect();
    assert_that!(views).contains_all_of(&[&("base/table".to_owned(), true), &("base/chart".to_owned(), true)]);
}
