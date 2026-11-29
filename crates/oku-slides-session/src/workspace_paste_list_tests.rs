//! Pasting an element whose flat list is bound to deck data copies that data, as a chart's
//! view; a cut in the same tab moves the element, binding kept (t-1814).

use oku_slides_core::{ListBinding, ParamValue};
use serde_json::{Value, json};
use speculoos::prelude::*;

use super::workspace_paste_tests::{Two, add, op, two_with};
use crate::test_support::png;

/// A pack widget whose flat list `photos` has an `asset` column `img` and a `legende`.
const GALERIE: &str = r#"#import "/oku-slides/lib.typ": widget, params as p
#let widget = widget("galerie", label: "Galerie",
  params: (photos: p.list(label: "Photos", item: (img: p.asset(), legende: p.plain()))),
  (args, ctx) => [#args.photos.len()])
"#;

/// The `frise` element `id` on `s-libre`, its `etapes` bound to `data` (`date` `c1`, `texte` `c2`).
fn frise(id: &str, data: &str) -> Value {
    json!({ "id": id, "kind": "deck/frise", "frame": { "x": 0, "y": 0, "w": 400, "h": 100 },
        "params": { "etapes": { "data": data, "fields": { "date": "c1", "texte": "c2" } } } })
}

/// The `galerie` element `id` on `s-libre`, its `photos` bound to `data` (`img` `c1`).
fn galerie(id: &str, data: &str) -> Value {
    json!({ "id": id, "kind": "deck/galerie", "frame": { "x": 0, "y": 0, "w": 400, "h": 100 },
        "params": { "photos": { "data": data, "fields": { "img": "c1" } } } })
}

/// A table of the text columns `c1`, `c2` and one row `r1` of `cells`.
fn table(cells: [&str; 2]) -> Value {
    json!({ "generation": "g1", "columns": [{ "id": "c1", "name": "date" }, { "id": "c2", "name": "texte" }],
        "rows": [{ "id": "r1", "cells": cells }] })
}

/// Two tabs with the test widgets `frise` and `galerie`; `a` holds `d7` (`steps`) shown by the
/// frise `fr` on `s-libre`.
fn two_frises() -> Two {
    let t = two_with(None);
    for tab in [t.a.clone(), t.b.clone()] {
        t.on(&tab, |s| {
            crate::test_support::set_frise_widget(s);
            s.set_widget(None, "galerie", GALERIE.into()).unwrap_or_else(|e| panic!("galerie: {}", e.one_line()));
        });
    }
    let ops = vec![
        op(json!({ "op": "add_data", "id": "d7", "name": "steps", "table": table(["2019", "Création"]) })),
        op(add(frise("fr", "d7"))),
    ];
    t.on(&t.a.clone(), |s| s.apply("frise", ops, None)).unwrap_or_else(|e| panic!("{}", e.one_line()));
    t
}

/// The binding of the list `param` of `element` on `s-libre` in `tab`.
fn binding(t: &Two, tab: &str, element: &str, param: &str) -> ListBinding {
    let deck = t.deck(tab);
    let slide = deck.slide("s-libre").unwrap_or_else(|| panic!("s-libre"));
    let e = slide.locate(element).map_or_else(|| panic!("{element} absent"), |l| l.element.clone());
    match e.params.get(param) {
        Some(ParamValue::Value(v)) => ListBinding::from_value(v).unwrap_or_else(|| panic!("not a binding: {v}")),
        other => panic!("{element} {param} is no binding: {other:?}"),
    }
}

fn ok(r: crate::Result<crate::WorkspaceOutcome>) {
    r.map_or_else(|e| panic!("{}", e.one_line()), |_| ());
}

#[test]
fn paste_element_with_list_copies_its_data() {
    let t = two_frises();
    ok(t.paste(&t.a, &t.a, &[add(frise("fr2", "d7"))]));
    assert_that!(t.names(&t.a)).is_equal_to(vec!["steps".to_owned(), "steps_2".to_owned()]);
    let (copy, data) = t.named(&t.a, "steps_2");
    let pasted = binding(&t, &t.a, "fr2", "etapes");
    assert_that!(pasted.data.as_str()).is_equal_to(copy.as_str());
    assert_that!(data.table().map(|d| d.rows.len())).is_equal_to(Some(1));
    assert_that!(binding(&t, &t.a, "fr", "etapes").data.as_str()).is_equal_to("d7");
}

#[test]
fn paste_two_elements_sharing_list_data_copies_it_once() {
    let t = two_frises();
    ok(t.paste(&t.a, &t.b, &[add(frise("fr", "d7")), add(frise("fr2", "d7"))]));
    assert_that!(t.names(&t.b)).is_equal_to(vec!["steps".to_owned()]);
    let (copy, _) = t.named(&t.b, "steps");
    assert_that!(binding(&t, &t.b, "fr", "etapes").data.as_str()).is_equal_to(copy.as_str());
    assert_that!(binding(&t, &t.b, "fr2", "etapes").data.as_str()).is_equal_to(copy.as_str());
}

#[test]
fn paste_list_with_taken_data_name_draws_new_name() {
    let t = two_frises();
    let taken = op(json!({ "op": "add_data", "id": "d1", "name": "steps", "table": table(["1990", "Autre"]) }));
    t.on(&t.b.clone(), |s| s.apply("données", vec![taken], None)).unwrap_or_else(|e| panic!("{}", e.one_line()));
    ok(t.paste(&t.a, &t.b, &[add(frise("fr", "d7"))]));
    assert_that!(t.names(&t.b)).is_equal_to(vec!["steps".to_owned(), "steps_2".to_owned()]);
    let (copy, _) = t.named(&t.b, "steps_2");
    assert_that!(binding(&t, &t.b, "fr", "etapes").data.as_str()).is_equal_to(copy.as_str());
}

#[test]
fn paste_list_with_missing_asset_cell_keeps_issue() {
    let t = two_frises();
    let missing = format!("sha256:{}", "c".repeat(64));
    let ops = vec![
        op(json!({ "op": "add_data", "id": "d8", "name": "photos", "table": table([missing.as_str(), "x"]) })),
        op(add(galerie("ga", "d8"))),
    ];
    t.on(&t.a.clone(), |s| s.apply("galerie", ops, None)).unwrap_or_else(|e| panic!("{}", e.one_line()));
    ok(t.paste(&t.a, &t.b, &[add(galerie("ga", "d8"))]));
    let issues = t.on(&t.b.clone(), |s| s.list_issues());
    let ids: Vec<&str> = issues.iter().map(|i| i.message.id()).collect();
    assert_that!(ids).is_equal_to(vec!["issue-list-cell-invalid"]);
    assert_that!(t.on(&t.b.clone(), |s| s.doc.sources.assets.contains_key(&missing))).is_false();
}

#[test]
fn paste_list_asset_cited_by_no_other_element_is_carried() {
    let t = two_frises();
    let bytes = png(4, 4, 31);
    let asset = t.on(&t.a.clone(), |s| {
        let r = s.attach(crate::agent::Upload::new(bytes.clone(), ""), &[]).unwrap_or_else(|e| panic!("{e:?}"));
        r.id().to_owned()
    });
    let ops = vec![
        op(json!({ "op": "add_data", "id": "d8", "name": "photos", "table": table([asset.as_str(), "x"]) })),
        op(add(galerie("ga", "d8"))),
    ];
    t.on(&t.a.clone(), |s| s.apply("galerie", ops, None)).unwrap_or_else(|e| panic!("{}", e.one_line()));
    assert_that!(t.on(&t.a.clone(), |s| s.doc.sources.assets.get(&asset).cloned())).is_equal_to(Some(bytes.clone()));
    ok(t.paste(&t.a, &t.b, &[add(galerie("ga", "d8"))]));
    assert_that!(t.on(&t.b.clone(), |s| s.doc.sources.assets.get(&asset).cloned())).is_equal_to(Some(bytes));
    assert_that!(t.on(&t.b.clone(), |s| s.list_issues())).is_empty();
}

#[test]
fn cut_paste_keeps_list_binding() {
    let t = two_frises();
    let before = t.names(&t.a);
    // A cut and paste in the same tab is a move: the element keeps its binding.
    let mv = op(json!({ "op": "move_element", "slide": "s-libre", "element": "fr",
        "to": { "owner": { "slide": "s-constat" }, "param": "blocks" } }));
    t.on(&t.a.clone(), |s| s.apply("couper", vec![mv], None)).unwrap_or_else(|e| panic!("{}", e.one_line()));
    let deck = t.deck(&t.a);
    let moved = deck.slide("s-constat").and_then(|s| s.locate("fr")).map(|l| l.element.clone());
    let stored = moved.and_then(|e| e.params.get("etapes").cloned());
    let Some(ParamValue::Value(v)) = &stored else { panic!("fr lost its binding: {stored:?}") };
    let b = ListBinding::from_value(v).unwrap_or_else(|| panic!("not a binding: {v}"));
    assert_that!(b.data.as_str()).is_equal_to("d7");
    assert_that!(t.names(&t.a)).is_equal_to(before);
}

#[test]
fn param_naming_unknown_asset_a_list_cell_also_names_is_refused() {
    let t = two_frises();
    let missing = format!("sha256:{}", "d".repeat(64));
    let ops = vec![
        op(json!({ "op": "add_data", "id": "d8", "name": "photos", "table": table([missing.as_str(), "x"]) })),
        op(add(galerie("ga", "d8"))),
        op(json!({ "op": "set_param", "target": { "slide": "s-libre", "element": "e-image" }, "param": "asset",
            "value": missing })),
    ];
    let err = t.on(&t.a.clone(), |s| s.apply("galerie", ops, None)).unwrap_err();
    assert_that!(err.kind()).is_equal_to(crate::SessionErrorKind::UnknownAsset);
}

#[test]
fn param_naming_unknown_asset_an_earlier_list_cell_names_is_refused() {
    let t = two_frises();
    let missing = format!("sha256:{}", "e".repeat(64));
    let ops = vec![
        op(json!({ "op": "add_data", "id": "d8", "name": "photos", "table": table([missing.as_str(), "x"]) })),
        op(add(galerie("ga", "d8"))),
    ];
    t.on(&t.a.clone(), |s| s.apply("galerie", ops, None)).unwrap_or_else(|e| panic!("{}", e.one_line()));
    let set = op(json!({ "op": "set_param", "target": { "slide": "s-libre", "element": "e-image" }, "param": "asset",
        "value": missing }));
    let err = t.on(&t.a.clone(), |s| s.apply("image", vec![set], None)).unwrap_err();
    assert_that!(err.kind()).is_equal_to(crate::SessionErrorKind::UnknownAsset);
}
