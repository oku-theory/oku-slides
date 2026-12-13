use oku_slides_core::{Issue, ListBinding, ListSpec, ParamValue};
use oku_slides_i18n::{Localize, Localizer, Message};
use speculoos::prelude::*;

use crate::test_support::ATELIER;
use crate::{Request, Session, SessionErrorKind};

const KPI: &str = r#"#import "/oku-slides/lib.typ": widget, field, params as p
#let widget = widget("kpi", params: (value: p.plain()), (args, ctx) => field(ctx, "value", args.value))
"#;

const KPI_V2: &str = r#"#import "/oku-slides/lib.typ": widget, field, params as p
#let widget = widget("kpi", params: (value: p.plain(), label: p.plain()), (args, ctx) => field(ctx, "value", args.value))
"#;

const COMMON: &str = "#let cadre(body) = block(inset: 8pt, body)\n";

const FRAMED: &str = r#"#import "/oku-slides/lib.typ": widget, field, params as p
#import "_commun.typ": cadre
#let widget = widget("cadre", params: (value: p.plain()), (args, ctx) => cadre(field(ctx, "value", args.value)))
"#;

/// A pack tab of the empty widget pack `atelier`, on a fresh folder.
///
/// Its preview deck pins `atelier`.
fn editing(data: &std::path::Path) -> Session {
    let mut opener = crate::test_support::session_on(data);
    crate::test_support::pin_atelier(&mut opener);
    crate::test_support_packs::pack_tab_from(&mut opener, data, ATELIER)
}

/// Une session en mode deck dont les fichiers de widgets sont bornés : ses écritures vont au pack `deck`, vide.
fn bounded(data: &std::path::Path, max_widget_kib: usize, max_widgets: usize) -> Session {
    let mut settings = crate::test_support::settings_on(data);
    settings.render.max_widget_kib = max_widget_kib;
    settings.render.max_widgets = max_widgets;
    crate::test_support::session_with(settings)
}

#[test]
fn set_widget_twice_then_save_makes_one_version_holding_the_file() {
    let data = crate::test_support::fresh_dir("oku-slides-widgets-");
    let mut s = editing(data.path());
    s.set_widget(None, "kpi", KPI.into()).unwrap();
    s.set_widget(None, "kpi", KPI_V2.into()).unwrap();
    s.save_pack(false).unwrap();
    let lib = crate::test_support::library_of(&s);
    // La première, puis la seule version de la séance.
    assert_that!(lib.versions(ATELIER).len()).is_equal_to(2);
    let current = lib.current_version(ATELIER).unwrap();
    let kpi = oku_slides_core::WidgetFile::parse("kpi").unwrap();
    assert_that!(current.files.widget(&kpi)).is_equal_to(Some(KPI_V2));
    assert_that!(current.manifest.parent.is_some()).is_true();
}

/// Mode pack sur un pack du deck seul : l'écriture d'un widget reste dans le deck.
#[test]
fn set_widget_in_pack_mode_on_a_deck_only_pack_writes_no_library() {
    let data = crate::test_support::fresh_dir("oku-slides-widgets-");
    let mut owner = crate::test_support::session_on(data.path());
    let r = crate::test_support::adopt_deck_only_pack(&mut owner);
    let before = crate::test_support::library_files(data.path());
    let mut s = crate::test_support_packs::deck_pack_tab_of(&mut owner, data.path(), r.id);
    s.set_widget(None, "kpi", KPI.into()).unwrap();
    s.set_widget(None, "kpi", KPI_V2.into()).unwrap();
    assert_that!(crate::test_support::library_files(data.path())).is_equal_to(before);
    assert_that!(crate::test_support::library_of(&s).versions(r.id)).is_empty();
    let edit = s.snapshot().editing.map(|e| e.mode.clone()).unwrap();
    let version = edit.session_version.clone().unwrap();
    let crate::Mode::Pack { preview, .. } = &s.mode else { panic!("mode pack attendu") };
    let files = preview.sources.packs.get(&version).cloned().unwrap();
    let kpi = oku_slides_core::WidgetFile::parse("kpi").unwrap();
    assert_that!(files.widget(&kpi)).is_equal_to(Some(KPI_V2));
    assert_that!(files.scope().unwrap()).is_equal_to(oku_slides_core::PackScope::Deck);
    assert_that!(edit.deck_only).is_true();
}

#[test]
fn set_widget_returns_the_status_with_its_schema() {
    let data = crate::test_support::fresh_dir("oku-slides-widgets-");
    let mut s = editing(data.path());
    let change = s.set_widget(None, "kpi", KPI.into()).unwrap();
    assert_that!(change.status.is_valid()).is_true();
    assert_that!(change.status.schema.as_ref().map(|w| w.params.len())).is_equal_to(Some(1));
    assert_that!(change.broken).is_empty();
    let reply: serde_json::Value = serde_json::from_str(&s.handle(Request::Widgets).unwrap()).unwrap();
    assert_that!(reply["widgets"].get("atelier/kpi").is_some()).is_true();
}

#[test]
fn set_widget_on_common_reports_the_widgets_it_broke() {
    let data = crate::test_support::fresh_dir("oku-slides-widgets-");
    let mut s = editing(data.path());
    s.set_widget(None, "_commun", COMMON.into()).unwrap();
    assert_that!(s.set_widget(None, "cadre", FRAMED.into()).unwrap().status.is_valid()).is_true();
    let change = s.set_widget(None, "_commun", "#let cadre = (".into()).unwrap();
    let broken: Vec<&str> = change.broken.iter().map(|b| b.name.as_str()).collect();
    assert_that!(broken).is_equal_to(vec!["cadre"]);
    assert_that!(change.status.diagnostics.iter().any(|d| d.error && d.line == Some(1))).is_true();
}

#[test]
fn widget_status_lists_common_first() {
    let data = crate::test_support::fresh_dir("oku-slides-widgets-");
    let mut s = editing(data.path());
    s.set_widget(None, "kpi", KPI.into()).unwrap();
    s.set_widget(None, "_commun", COMMON.into()).unwrap();
    let names: Vec<String> = s.widget_status(None).unwrap().into_iter().map(|w| w.name.to_string()).collect();
    assert_that!(names).is_equal_to(vec!["_commun".to_owned(), "kpi".to_owned()]);
    assert_that!(s.widget_source(None, "kpi").unwrap()).is_equal_to(KPI.to_owned());
}

/// Un widget d'élément qui empile ses enfants.
const PILE: &str = r#"#import "/oku-slides/lib.typ": widget, params as p
#let widget = widget("pile", params: (children: p.slot(mode: "flow")), (args, ctx) => stack(..args.children.map(c => c.body)))
"#;

/// En mode pack sur `atelier` : les widgets `kpi` et `pile`, l'exemple de `pile` portant un `kpi`.
fn example_using_kpi(data: &std::path::Path) -> Session {
    let mut s = editing(data);
    s.set_widget(None, "kpi", KPI.into()).unwrap();
    s.set_widget(None, "pile", PILE.into()).unwrap();
    let t = s.widget_target(None).unwrap();
    let mut manifest = crate::pack::PackManifest::from_files(&t.files).unwrap();
    let kpi = serde_json::json!([{ "id": "k", "kind": "atelier/kpi", "params": { "value": "1" } }]);
    let example = serde_json::Map::from_iter([("children".to_owned(), kpi)]);
    manifest.examples.insert(oku_slides_core::WidgetFile::parse("pile").unwrap(), example);
    let widgets = t.files.widgets().clone();
    s.commit_manifest(&t, manifest, widgets).unwrap();
    s
}

#[test]
fn remove_widget_used_by_an_example_is_refused_with_the_example_names() {
    let data = crate::test_support::fresh_dir("oku-slides-widgets-");
    let mut s = example_using_kpi(data.path());
    let err = s.remove_widget(None, "kpi").unwrap_err();
    assert_that!(err.kind()).is_equal_to(SessionErrorKind::WidgetInUse);
    let shown = oku_slides_i18n::Localize::localize(&err, &s.localizer);
    let expected =
        s.localizer.tr_with("session-widget-in-use", &[("name", "atelier/kpi".into()), ("uses", "pile".into())]);
    assert_that!(shown).is_equal_to(expected);
}

#[test]
fn remove_widget_used_by_a_saved_example_is_refused_in_deck_mode() {
    let data = crate::test_support::fresh_dir("oku-slides-widgets-");
    let mut tab = example_using_kpi(data.path());
    tab.save_pack(false).unwrap();
    drop(tab);
    // Mode deck : aucune slide du deck ne l'utilise, seul l'exemple enregistré de `pile`.
    let mut s = crate::test_support::session_on(data.path());
    let atelier = crate::test_support::add_current(crate::test_support::library_of(&s), "atelier");
    s.apply("Atelier", vec![atelier], None).unwrap();
    let err = s.remove_widget(Some(&crate::test_support::ns("atelier")), "kpi").unwrap_err();
    assert_that!(err.kind()).is_equal_to(SessionErrorKind::WidgetInUse);
    assert_that!(err.one_line()).contains("pile");
}

#[test]
fn remove_widget_whose_own_example_uses_nothing_else_is_accepted() {
    let data = crate::test_support::fresh_dir("oku-slides-widgets-");
    let mut s = example_using_kpi(data.path());
    assert_that!(s.remove_widget(None, "pile").is_ok()).is_true();
}

#[test]
fn remove_layout_in_pack_mode_is_not_refused_by_its_own_slide() {
    let data = crate::test_support::fresh_dir("oku-slides-widgets-");
    let mut s = crate::test_support_packs::pack_tab_of(data.path(), crate::ESSENTIEL_PACK);
    assert_that!(s.remove_widget(None, "end").is_ok()).is_true();
}

#[test]
fn set_widget_with_an_empty_source_removes_the_file() {
    let data = crate::test_support::fresh_dir("oku-slides-widgets-");
    let mut s = editing(data.path());
    s.set_widget(None, "kpi", KPI.into()).unwrap();
    s.set_widget(None, "kpi", String::new()).unwrap();
    assert_that!(s.widget_status(None).unwrap()).is_empty();
}

#[test]
fn rename_widget_renames_the_file_and_its_declared_name() {
    let data = crate::test_support::fresh_dir("oku-slides-widgets-");
    let mut s = editing(data.path());
    s.set_widget(None, "kpi", KPI.into()).unwrap();
    let statuses = s.rename_widget(None, "kpi", "indicateur").unwrap();
    assert_that!(statuses.iter().map(|w| w.name.as_str()).collect::<Vec<_>>()).is_equal_to(vec!["indicateur"]);
    assert_that!(statuses[0].is_valid()).is_true();
    assert_that!(s.widget_source(None, "indicateur").unwrap().as_str()).contains("widget(\"indicateur\"");
}

#[test]
fn widget_source_common_without_its_file_is_empty() {
    let data = crate::test_support::fresh_dir("oku-slides-widgets-");
    let s = bounded(data.path(), 1, 1);
    assert_that!(s.widget_source(None, "_commun").map_err(|e| e.kind())).is_equal_to(Ok(String::new()));
}

#[test]
fn widget_operations_refuse_bad_names_unknown_files_and_limits() {
    let data = crate::test_support::fresh_dir("oku-slides-widgets-");
    let mut s = bounded(data.path(), 1, 1);
    assert_that!(s.set_widget(None, "Kpi", KPI.into()).unwrap_err().kind())
        .is_equal_to(SessionErrorKind::InvalidWidget);
    assert_that!(s.widget_source(None, "absent").unwrap_err().kind()).is_equal_to(SessionErrorKind::UnknownWidget);
    assert_that!(s.set_widget(None, "kpi", "x".repeat(2048)).unwrap_err().kind())
        .is_equal_to(SessionErrorKind::InvalidWidget);
    s.set_widget(None, "kpi", KPI.into()).unwrap();
    assert_that!(s.set_widget(None, "autre", KPI.into()).unwrap_err().kind())
        .is_equal_to(SessionErrorKind::InvalidWidget);
    assert_that!(s.rename_widget(None, "kpi", "_commun").unwrap_err().kind())
        .is_equal_to(SessionErrorKind::InvalidWidget);
}

#[test]
fn set_widget_that_breaks_a_widget_posts_no_broken_widgets_notice() {
    let data = crate::test_support::fresh_dir("oku-slides-widgets-");
    let mut s = editing(data.path());
    s.set_widget(None, "kpi", "#let widget = (".into()).unwrap();
    assert_that!(s.doc.notice).is_none();
    // Hors écriture, l'avis revient : une session neuve sur la version cassée le pose.
    s.save_pack(false).unwrap();
    drop(s);
    let s = crate::test_support_packs::pack_tab_of(data.path(), ATELIER);
    assert_that!(s.doc.notice.as_deref().unwrap_or_default()).contains("kpi");
}

#[test]
fn set_widget_in_pack_mode_changes_the_pack_version_of_the_snapshot_each_time() {
    // L'interface relit le panneau Widgets quand `templates.version | editing.base` change.
    let data = crate::test_support::fresh_dir("oku-slides-widgets-");
    let mut s = editing(data.path());
    let signal = |s: &Session| {
        let snap = s.snapshot();
        (
            snap.widgets.get(&crate::test_support::ns("atelier")).map(|r| r.version.clone()),
            snap.editing.map(|e| e.base.clone()),
        )
    };
    let before = signal(&s);
    s.set_widget(None, "kpi", KPI.into()).unwrap();
    let first = signal(&s);
    s.set_widget(None, "kpi", KPI_V2.into()).unwrap();
    let second = signal(&s);
    assert_that!(first).is_not_equal_to(before.clone());
    assert_that!(second).is_not_equal_to(first.clone());
    assert_that!(second.0).is_equal_to(second.1.clone());
}

const QUOTE: &str = r#"#import "/oku-slides/lib.typ": widget, field, params as p
#let widget = widget("quote", params: (body: p.plain()), (args, ctx) => field(ctx, "body", args.body))
"#;

const QUOTE_FAILING: &str = r#"#import "/oku-slides/lib.typ": widget, field, params as p
#let widget = widget("quote", params: (body: p.plain()), (args, ctx) => panic("corps fautif"))
"#;

/// En édition du pack `atelier`, une slide hôte de contenu porte un élément `quote`.
fn layout_using_quote(data: &std::path::Path) -> Session {
    let mut s = editing(data);
    s.set_widget(None, "quote", QUOTE.into()).unwrap();
    // Une slide hôte d'`essentiel`, que le deck de travail d'un pack de widgets épingle.
    crate::test_support::host_slide(
        &mut s,
        serde_json::json!({ "id": "t-q", "kind": oku_slides_core::kinds::essentiel::CONTENT, "params": { "blocks": [
            { "id": "q", "kind": "atelier/quote", "params": { "body": "Tout coule." } }
        ] } }),
    );
    s
}

#[test]
fn set_widget_whose_body_fails_in_a_layout_keeps_the_version_and_returns_diagnostics() {
    let data = crate::test_support::fresh_dir("oku-slides-widgets-");
    let mut s = layout_using_quote(data.path());
    let change = s.set_widget(None, "quote", QUOTE_FAILING.into()).unwrap();
    // Choix du mode pack : la version reste écrite, le rendu rend ses diagnostics.
    assert_that!(change.saved).is_true();
    assert_that!(change.status.diagnostics.iter().any(|d| d.error && d.message.contains("corps fautif"))).is_true();
    let current = crate::test_support::library_of(&s).current_version(ATELIER).unwrap();
    let quote = oku_slides_core::WidgetFile::parse("quote").unwrap();
    assert_that!(current.files.widget(&quote)).is_equal_to(Some(QUOTE_FAILING));
    assert_that!(s.widget_source(None, "quote").unwrap()).is_equal_to(QUOTE_FAILING.to_owned());
}

#[test]
fn set_widget_with_the_same_source_commits_nothing() {
    let data = crate::test_support::fresh_dir("oku-slides-widgets-");
    let mut s = editing(data.path());
    s.set_widget(None, "kpi", KPI.into()).unwrap();
    let before = crate::test_support::library_of(&s).current(ATELIER);
    let crate::Mode::Pack { preview, .. } = &mut s.mode else { panic!("mode pack attendu") };
    preview.dirty = false;
    let change = s.set_widget(None, "kpi", KPI.into()).unwrap();
    assert_that!(change.status.is_valid()).is_true();
    let crate::Mode::Pack { preview, .. } = &s.mode else { panic!("mode pack attendu") };
    assert_that!(preview.dirty).is_false();
    assert_that!(crate::test_support::library_of(&s).current(ATELIER)).is_equal_to(before);
}

#[test]
fn successive_writes_in_pack_mode_keep_only_the_session_version_in_the_preview_sources() {
    let data = crate::test_support::fresh_dir("oku-slides-widgets-");
    let mut s = editing(data.path());
    let count = |s: &Session| {
        let crate::Mode::Pack { preview, .. } = &s.mode else { panic!("mode pack attendu") };
        // The pack document keeps its versions (a step may bring one back);
        // the preview deck, on the other hand, only has the session's.
        preview.sources.packs.len()
    };
    s.set_widget(None, "kpi", KPI.into()).unwrap();
    let first = count(&s);
    s.set_widget(None, "kpi", KPI_V2.into()).unwrap();
    s.set_widget(None, "kpi", KPI.into()).unwrap();
    assert_that!(count(&s)).is_equal_to(first);
}

#[test]
fn set_widget_with_a_nul_character_is_refused() {
    let data = crate::test_support::fresh_dir("oku-slides-widgets-");
    let mut s = editing(data.path());
    let err = s.set_widget(None, "kpi", format!("{KPI}\0")).unwrap_err();
    assert_that!(err.kind()).is_equal_to(SessionErrorKind::InvalidWidget);
    assert_that!(oku_slides_i18n::Localize::localize(&err, &oku_slides_i18n::Localizer::new(Some("fr"))))
        .contains("caractère nul");
    assert_that!(s.widget_source(None, "kpi").map_err(|e| e.kind())).is_equal_to(Err(SessionErrorKind::UnknownWidget));
}

#[test]
fn save_pack_whose_render_fails_keeps_the_version_and_posts_the_failure() {
    let data = crate::test_support::fresh_dir("oku-slides-widgets-");
    let mut s = layout_using_quote(data.path());
    s.set_widget(None, "quote", QUOTE_FAILING.into()).unwrap();
    let rename: oku_slides_core::Op =
        serde_json::from_value(serde_json::json!({ "op": "set_deck_param", "key": "title", "value": "Cassé" }))
            .unwrap();
    // Le rendu du document du pack échoue : l'op n'est pas appliquée,
    // mais l'enregistrement, lui, réussit.
    let _ = s.apply("Nom", vec![rename], None);
    s.doc.notice = None;
    s.save_pack(true).unwrap();
    let crate::Mode::Pack { edit, .. } = &s.mode else { panic!("mode pack attendu") };
    let lib = crate::test_support::library_of(&s);
    assert_that!(edit.pack).is_not_equal_to(ATELIER);
    assert_that!(lib.current(edit.pack)).is_equal_to(Some(edit.base.clone()));
    assert_that!(s.doc.dirty).is_false();
    assert_that!(s.doc.notice.as_deref().unwrap_or_default()).contains("corps fautif");
}

#[test]
fn rename_widget_to_an_existing_name_is_refused() {
    let data = crate::test_support::fresh_dir("oku-slides-widgets-");
    let mut s = editing(data.path());
    s.set_widget(None, "kpi", KPI.into()).unwrap();
    s.set_widget(None, "quote", QUOTE.into()).unwrap();
    let err = s.rename_widget(None, "kpi", "quote").unwrap_err();
    assert_that!(err.kind()).is_equal_to(SessionErrorKind::InvalidWidget);
    let shown = oku_slides_i18n::Localize::localize(&err, &s.localizer);
    assert_that!(shown).contains("« quote » existe déjà");
    assert_that!(s.widget_source(None, "kpi").unwrap()).is_equal_to(KPI.to_owned());
    assert_that!(s.widget_source(None, "quote").unwrap()).is_equal_to(QUOTE.to_owned());
}

#[test]
fn a_widget_broken_before_a_common_change_is_not_listed_as_broken_by_it() {
    let data = crate::test_support::fresh_dir("oku-slides-widgets-");
    let mut s = editing(data.path());
    s.set_widget(None, "_commun", COMMON.into()).unwrap();
    s.set_widget(None, "cadre", FRAMED.into()).unwrap();
    let old = FRAMED.replace("widget(\"cadre\"", "widget(\"vieux\"").replace("cadre(field", "cadre(field(");
    assert_that!(s.set_widget(None, "vieux", old).unwrap().status.is_valid()).is_false();
    let change = s.set_widget(None, "_commun", "#let cadre = (".into()).unwrap();
    let broken: Vec<&str> = change.broken.iter().map(|b| b.name.as_str()).collect();
    assert_that!(broken).is_equal_to(vec!["cadre"]);
}

fn user_write(s: &mut Session, source: String) {
    s.handle(Request::SetWidget { pack: None, name: "quote".into(), source }).unwrap();
}

fn notes(s: &mut Session) -> String {
    s.agent_context(&crate::agent::AgentUi::default())
}

#[test]
fn noted_user_write_after_agent_write_tells_the_agent() {
    let data = crate::test_support::fresh_dir("oku-slides-widgets-");
    let mut s = editing(data.path());
    s.set_widget_by_agent(None, "quote", QUOTE.into()).unwrap();
    user_write(&mut s, format!("{QUOTE}// v2\n"));
    assert_that!(notes(&mut s).as_str()).contains("user edited widget quote after you");
}

#[test]
fn noted_user_write_twice_tells_the_agent_once() {
    let data = crate::test_support::fresh_dir("oku-slides-widgets-");
    let mut s = editing(data.path());
    s.set_widget_by_agent(None, "quote", QUOTE.into()).unwrap();
    user_write(&mut s, format!("{QUOTE}// v2\n"));
    notes(&mut s);
    user_write(&mut s, format!("{QUOTE}// v3\n"));
    assert_that!(notes(&mut s).contains("after you")).is_false();
}

#[test]
fn noted_user_write_without_agent_write_says_nothing() {
    let data = crate::test_support::fresh_dir("oku-slides-widgets-");
    let mut s = editing(data.path());
    user_write(&mut s, QUOTE.into());
    assert_that!(notes(&mut s).contains("after you")).is_false();
}

#[test]
fn set_widget_by_agent_deleting_leaves_no_mark() {
    let data = crate::test_support::fresh_dir("oku-slides-widgets-");
    let mut s = editing(data.path());
    s.set_widget_by_agent(None, "quote", QUOTE.into()).unwrap();
    s.set_widget_by_agent(None, "quote", String::new()).unwrap();
    user_write(&mut s, QUOTE.into());
    assert_that!(notes(&mut s).contains("after you")).is_false();
}

#[test]
fn set_widget_by_agent_in_pack_mode_turn_can_be_undone() {
    let data = crate::test_support::fresh_dir("oku-slides-widgets-");
    let mut s = editing(data.path());
    s.begin_turn(1, "widget kpi");
    s.set_widget_by_agent(None, "kpi", KPI.into()).unwrap();
    s.end_turn();
    assert_that!(s.snapshot().can_undo).is_true();
}

#[test]
fn two_widget_writes_in_pack_mode_turn_are_one_step_labelled_by_the_turn() {
    let data = crate::test_support::fresh_dir("oku-slides-widgets-");
    let mut s = editing(data.path());
    s.begin_turn(1, "deux écritures");
    s.set_widget_by_agent(None, "kpi", KPI.into()).unwrap();
    s.set_widget_by_agent(None, "kpi", KPI_V2.into()).unwrap();
    s.end_turn();
    assert_that!(s.snapshot().undo_label.as_deref()).is_equal_to(Some("Agent : deux écritures"));
}

#[test]
fn two_widget_writes_in_pack_mode_outside_a_turn_merge_into_one_step() {
    let data = crate::test_support::fresh_dir("oku-slides-widgets-");
    let mut s = editing(data.path());
    s.set_widget(None, "kpi", KPI.into()).unwrap();
    let steps = s.doc.sources.undo_steps();
    s.set_widget(None, "kpi", KPI_V2.into()).unwrap();
    assert_that!(s.doc.sources.undo_steps()).is_equal_to(steps);
}

/// Une écriture hors tour (V1), puis un tour de l'agent (V2) ; rend la base V1.
fn written_then_agent_turn(s: &mut Session) -> oku_slides_core::PackVersion {
    s.set_widget(None, "kpi", KPI.into()).unwrap();
    let v1 = s.snapshot().editing.unwrap().base.clone();
    s.begin_turn(1, "v2");
    s.set_widget_by_agent(None, "kpi", KPI_V2.into()).unwrap();
    s.end_turn();
    v1
}

#[test]
fn undo_of_a_pack_turn_restores_the_widget_source() {
    let data = crate::test_support::fresh_dir("oku-slides-widgets-");
    let mut s = editing(data.path());
    written_then_agent_turn(&mut s);
    s.undo().unwrap();
    assert_that!(s.widget_source(None, "kpi").unwrap()).is_equal_to(KPI.to_owned());
}

#[test]
fn undo_of_a_pack_turn_brings_the_replaced_version_back_to_the_library() {
    let data = crate::test_support::fresh_dir("oku-slides-widgets-");
    let mut s = editing(data.path());
    let v1 = written_then_agent_turn(&mut s);
    s.undo().unwrap();
    assert_that!(crate::test_support::library_of(&s).version(ATELIER, &v1).is_some()).is_true();
}

#[test]
fn redo_of_a_pack_turn_restores_the_turn_source() {
    let data = crate::test_support::fresh_dir("oku-slides-widgets-");
    let mut s = editing(data.path());
    written_then_agent_turn(&mut s);
    s.undo().unwrap();
    s.redo().unwrap();
    assert_that!(s.widget_source(None, "kpi").unwrap()).is_equal_to(KPI_V2.to_owned());
}

#[test]
fn undo_to_the_parent_leaves_the_preview_on_the_parent_version() {
    let data = crate::test_support::fresh_dir("oku-slides-widgets-");
    let mut s = editing(data.path());
    let parent = s.snapshot().editing.unwrap().parent.clone();
    s.begin_turn(1, "kpi");
    s.set_widget_by_agent(None, "kpi", KPI.into()).unwrap();
    s.end_turn();
    s.undo().unwrap();
    assert_that!(crate::test_support::preview_pin(&s, "atelier").map(|r| r.version)).is_equal_to(parent);
}

#[test]
fn undo_to_the_parent_clears_the_session_version() {
    let data = crate::test_support::fresh_dir("oku-slides-widgets-");
    let mut s = editing(data.path());
    s.begin_turn(1, "kpi");
    s.set_widget_by_agent(None, "kpi", KPI.into()).unwrap();
    s.end_turn();
    s.undo().unwrap();
    assert_that!(s.snapshot().editing.unwrap().session_version).is_none();
}

#[test]
fn undo_of_a_widget_write_made_before_a_silent_save_restores_its_source() {
    let data = crate::test_support::fresh_dir("oku-slides-widgets-");
    let mut s = editing(data.path());
    s.set_widget(None, "kpi", KPI.into()).unwrap();
    s.begin_turn(1, "v2");
    s.set_widget_by_agent(None, "kpi", KPI_V2.into()).unwrap();
    s.end_turn();
    s.save_pack(false).unwrap();
    s.undo().unwrap();
    assert_that!(s.widget_source(None, "kpi").unwrap()).is_equal_to(KPI.to_owned());
}

#[test]
fn save_as_copy_starts_the_pack_document_without_undo_history() {
    let data = crate::test_support::fresh_dir("oku-slides-widgets-");
    let mut s = editing(data.path());
    s.set_widget(None, "kpi", KPI.into()).unwrap();
    s.save_pack(true).unwrap();
    assert_that!(s.snapshot().can_undo).is_false();
}

#[test]
fn undo_of_a_write_on_the_copy_keeps_editing_the_copy() {
    let data = crate::test_support::fresh_dir("oku-slides-widgets-");
    let mut s = editing(data.path());
    s.set_widget(None, "kpi", KPI.into()).unwrap();
    s.save_pack(true).unwrap();
    let copy = s.snapshot().editing.unwrap().pack;
    s.set_widget(None, "kpi", KPI_V2.into()).unwrap();
    s.undo().unwrap();
    assert_that!((s.snapshot().editing.unwrap().pack, s.widget_source(None, "kpi").unwrap()))
        .is_equal_to((copy, KPI.to_owned()));
}

/// The test timeline with a nested `notes` column on each step: its steps stay inline.
fn nested_frise() -> String {
    let column = r#"texte: p.plain(label: "Étape", default: "Nouvelle étape")"#;
    assert_that!(crate::test_support::FRISE_TEST.contains(column)).is_true();
    let nested = format!(r#"{column}, notes: p.list(label: "Notes", item: (n: p.plain(label: "Note")))"#);
    crate::test_support::FRISE_TEST.replace(column, &nested)
}

/// The fixture with the nested timeline `fr` on `s-constat`, its four default steps inline (as
/// in `issue_1811`).
fn nested_frise_session(data: &std::path::Path) -> Session {
    let mut s = crate::lib_tests_support::session_in(data);
    s.open(&crate::lib_tests_support::fixture_path()).unwrap_or_else(|e| panic!("open: {}", e.one_line()));
    s.set_widget(None, "frise", nested_frise()).unwrap_or_else(|e| panic!("nested: {}", e.one_line()));
    crate::lib_tests_support::add_frise_to(&mut s);
    assert_that!(matches!(frise_etapes(&s), Some(ParamValue::List(items)) if items.len() == 4)).is_true();
    s
}

/// The `etapes` value of the timeline `fr` on `s-constat`.
fn frise_etapes(s: &Session) -> Option<ParamValue> {
    let located = s.deck().slide("s-constat").and_then(|sl| sl.locate("fr"));
    located.and_then(|l| l.element.params.get("etapes").cloned())
}

/// The ids of `fr`'s item boxes, then the text of each of its fields, as rendered.
fn frise_rendered(s: &Session) -> (Vec<String>, Vec<(String, String)>) {
    let view = s.slide("s-constat").unwrap_or_else(|e| panic!("slide: {}", e.one_line()));
    let items = view.items.iter().filter(|i| i.owner == "fr").map(|i| i.item.to_owned()).collect();
    let fields =
        view.fields.iter().filter(|f| f.owner == "fr").map(|f| (f.field.to_string(), f.text.to_string())).collect();
    (items, fields)
}

/// Whether the registry of `s` reads `etapes` of `deck/frise` as a flat list.
fn etapes_flat(s: &Session) -> bool {
    let schema = s.registry.get("deck/frise").unwrap_or_else(|| panic!("no deck/frise"));
    let param = schema.params.iter().find(|p| p.name == "etapes").unwrap_or_else(|| panic!("no etapes"));
    ListSpec::of(&param.name, &param.ty).is_some_and(|spec| spec.flat())
}

#[test]
fn set_widget_making_a_list_flat_lifts_it_in_the_same_step() {
    let data = crate::lib_tests_support::data_dir();
    let mut s = nested_frise_session(&data.0);
    let inline = frise_etapes(&s);
    let before = frise_rendered(&s);
    assert_that!(etapes_flat(&s)).is_false();

    s.set_widget(None, "frise", crate::test_support::FRISE_TEST.into())
        .unwrap_or_else(|e| panic!("flat: {}", e.one_line()));
    assert_that!(etapes_flat(&s)).is_true();
    let Some(ParamValue::Value(value)) = frise_etapes(&s) else { panic!("etapes is not a binding") };
    let binding = ListBinding::from_value(&value);
    let binding = binding.unwrap_or_else(|| panic!("etapes is not a binding: {value}"));
    assert_that!(s.deck().data[&binding.data].name.as_str()).is_equal_to("etapes");
    assert_that!(frise_rendered(&s)).is_equal_to(&before);
    assert_that!(s.snapshot().can_undo).is_true();

    // One step: the pin change and the lift go back together.
    s.undo().unwrap_or_else(|e| panic!("undo: {}", e.one_line()));
    assert_that!(frise_etapes(&s)).is_equal_to(&inline);
    assert_that!(etapes_flat(&s)).is_false();
}

#[test]
fn set_widget_lift_warnings_become_the_notice() {
    let data = crate::lib_tests_support::data_dir();
    let mut s = nested_frise_session(&data.0);
    let items = serde_json::json!([
        { "id": "a", "date": "2019", "texte": "Création", "notes": [{ "id": "n1", "n": "Une note" }] },
        { "id": "b", "date": "2021", "texte": "Client" },
    ]);
    let set = serde_json::from_value(serde_json::json!({ "op": "set_param",
        "target": { "slide": "s-constat", "element": "fr" }, "param": "etapes", "value": items }))
    .unwrap_or_else(|e| panic!("op: {e}"));
    s.apply("notes", vec![set], None).unwrap_or_else(|e| panic!("notes: {}", e.one_line()));
    s.doc.notice = None;

    s.set_widget(None, "frise", crate::test_support::FRISE_TEST.into())
        .unwrap_or_else(|e| panic!("flat: {}", e.one_line()));
    assert_that!(matches!(frise_etapes(&s), Some(ParamValue::Value(_)))).is_true();
    let message = Message::new("issue-list-lift-column-kept").arg("param", "etapes").arg("column", "notes");
    let kept = Issue { slide: Some("s-constat".to_owned()), element: Some("fr".to_owned()), message };
    let fr = kept.localize(&Localizer::new(Some("fr")));
    assert_that!(fr.as_str()).is_not_equal_to(kept.localize(&Localizer::new(Some("en"))).as_str());
    assert_that!(s.doc.notice.clone().unwrap_or_default()).contains(fr.as_str());
}

#[test]
fn set_widget_stripping_inline_chart_data_tells_it_beside_the_lift_warnings() {
    let data = crate::lib_tests_support::data_dir();
    let mut s = nested_frise_session(&data.0);
    let items = serde_json::json!([{ "id": "a", "texte": "Création", "notes": [{ "id": "n1", "n": "Une note" }] }]);
    let set = serde_json::from_value(serde_json::json!({ "op": "set_param",
        "target": { "slide": "s-constat", "element": "fr" }, "param": "etapes", "value": items }))
    .unwrap_or_else(|e| panic!("op: {e}"));
    s.apply("notes", vec![set], None).unwrap_or_else(|e| panic!("notes: {}", e.one_line()));
    // A param the nested timeline does not declare, holding a ref next to inline data: it stays
    // as is until a schema makes it a chart, whose data then do not lift.
    let mut deck = s.deck().clone();
    let slide = deck.slide_mut("s-constat").unwrap_or_else(|| panic!("no s-constat"));
    let blocks = slide.params.slots_mut().find(|(name, _)| *name == "blocks").map(|(_, children)| children);
    let blocks = blocks.unwrap_or_else(|| panic!("no blocks"));
    let fr = blocks.iter_mut().find(|e| e.id == "fr").unwrap_or_else(|| panic!("no fr"));
    let option = serde_json::json!({ "data": "absente", "dataset": { "source": [["a", "b"], ["x", 1]] } });
    fr.params.set("graphe".to_owned(), ParamValue::Value(option));
    s.doc.sources.apply_silent(deck).unwrap_or_else(|e| panic!("silent: {e:?}"));
    s.doc.notice = None;

    // The flat timeline, now with a chart param `graphe`.
    let with_chart = crate::test_support::FRISE_TEST.replace("params: (", r#"params: (graphe: p.host("chart"), "#);
    assert_that!(with_chart.as_str()).is_not_equal_to(crate::test_support::FRISE_TEST);
    s.set_widget(None, "frise", with_chart).unwrap_or_else(|e| panic!("flat: {}", e.one_line()));

    let graphe = s
        .deck()
        .slide("s-constat")
        .and_then(|sl| sl.locate("fr"))
        .and_then(|l| l.element.params.get("graphe").cloned());
    let Some(ParamValue::Value(graphe)) = graphe else { panic!("no graphe: {graphe:?}") };
    assert_that!(graphe.get("dataset")).is_none();
    let fr = Localizer::new(Some("fr"));
    let stripped = fr.tr_with("notice-unreadable-parts", &[("count", 1.into())]);
    assert_that!(stripped.as_str()).is_not_equal_to(
        Localizer::new(Some("en")).tr_with("notice-unreadable-parts", &[("count", 1.into())]).as_str(),
    );
    let message = Message::new("issue-list-lift-column-kept").arg("param", "etapes").arg("column", "notes");
    let kept = Issue { slide: Some("s-constat".to_owned()), element: Some("fr".to_owned()), message };
    let notice = s.doc.notice.clone().unwrap_or_default();
    assert_that!(notice.as_str()).contains(stripped.as_str());
    assert_that!(notice.as_str()).contains(kept.localize(&fr).as_str());
}

/// A `kpi` widget whose value is drawn in color `name`.
fn kpi_in(name: &str) -> String {
    format!(
        "#import \"/oku-slides/lib.typ\": widget, field, params as p, color-of\n#let widget = widget(\"kpi\", params: \
         (value: p.plain()), (args, ctx) => text(fill: color-of(ctx.tokens, \"{name}\"), field(ctx, \"value\", \
         args.value)))\n"
    )
}

#[test]
fn set_widget_by_agent_color_of_one_theme_only_is_refused_and_nothing_written() {
    let data = crate::test_support::fresh_dir("oku-slides-widgets-");
    let mut s = editing(data.path());
    let err = s.set_widget_by_agent(None, "kpi", kpi_in("surface-dark")).unwrap_err();
    assert_that!(err.kind()).is_equal_to(SessionErrorKind::InvalidWidget);
    assert_that!(s.widget_source(None, "kpi").map_err(|e| e.kind())).is_equal_to(Err(SessionErrorKind::UnknownWidget));
    let fr = Localizer::new(Some("fr"));
    let shown = Localize::localize(&err, &fr);
    assert_that!(shown).contains("« kpi »");
    assert_that!(shown).contains("surface-dark");
    assert_that!(shown).contains("accent-soft");
}

#[test]
fn set_widget_by_agent_base_color_accent_soft_is_written() {
    let data = crate::test_support::fresh_dir("oku-slides-widgets-");
    let mut s = editing(data.path());
    assert_that!(s.set_widget_by_agent(None, "kpi", kpi_in("accent-soft")).map(|c| c.saved).map_err(|e| e.kind()))
        .is_equal_to(Ok(true));
}

#[test]
fn set_widget_by_agent_keeps_a_theme_color_the_widget_already_named() {
    let data = crate::test_support::fresh_dir("oku-slides-widgets-");
    let mut s = editing(data.path());
    s.set_widget(None, "kpi", kpi_in("brand-ink")).unwrap();
    assert_that!(s.set_widget_by_agent(None, "kpi", format!("{}// v2\n", kpi_in("brand-ink")))).is_ok();
}

#[test]
fn set_widget_by_the_user_is_not_checked_for_theme_colors() {
    let data = crate::test_support::fresh_dir("oku-slides-widgets-");
    let mut s = editing(data.path());
    assert_that!(s.set_widget(None, "kpi", kpi_in("brand-ink"))).is_ok();
}
