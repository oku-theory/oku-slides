//! Worker tests on data, query results and bound assets, split from `serve_tests`.

use super::*;

/// A one-slide deck whose chart reads data `d`, or a data `data` names.
fn bound_chart_deck(data: &str) -> oku_slides_core::Deck {
    let json = serde_json::json!({
        "version": oku_slides_core::DECK_VERSION,
        "data": { "d": { "name": "ventes", "kind": "manual", "table": {
            "generation": "g",
            "columns": [{ "id": "m", "name": "Mois", "type": "text" }, { "id": "v", "name": "Ventes", "type": "number" }],
            "rows": ["r1", "r2"],
            "cells": { "r1/m": "Jan", "r1/v": 3, "r2/m": "Fév", "r2/v": 5 }
        } } },
        "slides": [{ "id": "s", "kind": oku_slides_core::kinds::essentiel::BLANK, "params": { "elements": [{
            "id": "g", "kind": oku_slides_core::kinds::base::CHART, "frame": { "x": 0, "y": 0, "w": 800, "h": 450 },
            "params": { "option": { "data": data, "xAxis": { "type": "category" }, "series": [{ "type": "bar" }] } }
        }] } }]
    });
    oku_slides_core::Deck::from_json(&json.to_string()).unwrap()
}

/// Renders `deck` as the host does: each data with `PutData`, then the deck without them.
fn page_svg(h: &mut Harness, mut deck: oku_slides_core::Deck) -> String {
    let mut data = Vec::new();
    for (id, d) in std::mem::take(&mut deck.data) {
        let put = Request::PutData { slot: 1, id: id.as_str().to_owned(), base: None };
        assert_that!(matches!(h.call(&put, &serde_json::to_vec(&*d).unwrap()).0, Response::Ok)).is_true();
        data.push(id.as_str().to_owned());
    }
    let (resp, _) = h.call(
        &Request::Render { slot: 1, deck: Box::new(deck), assets: vec![], data, results: vec![], lint: false },
        &[],
    );
    let Response::Compiled(header) = resp else { panic!("{resp:?}") };
    let (_, svg) = h.call(&Request::Svg { slot: 1, generation: header.generation, page: 0 }, &[]);
    String::from_utf8(svg).unwrap()
}

#[test]
fn worker_renders_bound_chart_through_set_deck() {
    let mut h = Harness::new();
    h.call(&Request::OpenSlot { slot: 1, fonts: vec![] }, &[]);
    let set = oku_slides_render::builtin_pack_set().unwrap();
    let packs = set.packs().iter().map(crate::client::wire).collect();
    assert_that!(matches!(h.call(&Request::SetWidgets { slot: 1, packs }, &[]).0, Response::Ok)).is_true();
    let defaults = oku_slides_render::builtin_component_defaults().unwrap();
    let layer = oku_slides_core::tokens::theme_layer(defaults.iter().map(|(ns, d)| (ns, d.clone())), []);
    h.call(&Request::SetTheme { slot: 1, tokens: Some(layer) }, &[]);
    // The chart is drawn as an embedded image; an unresolved view draws a failure frame instead.
    assert_that!(page_svg(&mut h, bound_chart_deck("d"))).contains("<image");
    assert_that!(page_svg(&mut h, bound_chart_deck("nowhere"))).does_not_contain("<image");
}

#[test]
fn serve_render_with_unsent_data_answers_missing_data() {
    let mut h = Harness::new();
    h.call(&Request::OpenSlot { slot: 1, fonts: vec![] }, &[]);
    let req = Request::Render {
        slot: 1,
        deck: Box::new(fixture_deck()),
        assets: vec![],
        data: vec!["sales".into()],
        results: vec![],
        lint: false,
    };
    let (resp, _) = h.call(&req, &[]);
    assert_that!(matches!(resp, Response::MissingData { ref ids } if ids == &["sales".to_owned()])).is_true();
}

#[test]
fn serve_put_data_with_base_outside_bases_folder_is_refused() {
    let mut h = Harness::new();
    let bases = tempfile::tempdir().unwrap();
    let elsewhere = tempfile::tempdir().unwrap();
    let hello = Request::Hello {
        version: crate::protocol::PROTOCOL_VERSION,
        canary: None,
        bases: Some(bases.path().to_owned()),
    };
    assert_that!(matches!(h.call(&hello, &[]).0, Response::Hello { .. })).is_true();
    h.call(&Request::OpenSlot { slot: 1, fonts: vec![] }, &[]);
    let (table, _file) = oku_slides_data::test_support::based_table(2, 2);
    let data = oku_slides_data::Data {
        name: "sales".into(),
        label: None,
        inline: false,
        source: oku_slides_data::Source::Manual(table),
    };
    let json = serde_json::to_vec(&data).unwrap();
    let base = Some(elsewhere.path().join("ab.parquet"));
    let (resp, _) = h.call(&Request::PutData { slot: 1, id: "sales".into(), base }, &json);
    assert_that!(matches!(resp, Response::Error { error: oku_slides_render::WireError::Setup { .. } })).is_true();
}

/// → a `PatchData` for an id the worker lacks is ignored: the next Render answers `MissingData`.
#[test]
fn serve_patch_data_of_unknown_id_leaves_it_missing() {
    let mut h = Harness::new();
    h.call(&Request::OpenSlot { slot: 1, fonts: vec![] }, &[]);
    let patch = oku_slides_data::CellPatch { set: vec![], removed: vec![] };
    let req = Request::PatchData { slot: 1, id: "sales".into() };
    assert_that!(matches!(h.call(&req, &serde_json::to_vec(&patch).unwrap()).0, Response::Ok)).is_true();
    let req = Request::Render {
        slot: 1,
        deck: Box::new(fixture_deck()),
        assets: vec![],
        data: vec!["sales".into()],
        results: vec![],
        lint: false,
    };
    let (resp, _) = h.call(&req, &[]);
    assert_that!(matches!(resp, Response::MissingData { ref ids } if ids == &["sales".to_owned()])).is_true();
}

/// → a `PatchData` edits the cached data: the page equals one drawn from the edited data sent whole.
#[test]
fn serve_patch_data_edits_the_cached_data() {
    let mut h = Harness::new();
    h.call(&Request::OpenSlot { slot: 1, fonts: vec![] }, &[]);
    let set = oku_slides_render::builtin_pack_set().unwrap();
    let packs = set.packs().iter().map(crate::client::wire).collect();
    h.call(&Request::SetWidgets { slot: 1, packs }, &[]);
    let defaults = oku_slides_render::builtin_component_defaults().unwrap();
    let layer = oku_slides_core::tokens::theme_layer(defaults.iter().map(|(ns, d)| (ns, d.clone())), []);
    h.call(&Request::SetTheme { slot: 1, tokens: Some(layer) }, &[]);
    let older = bound_chart_deck("d");
    let mut newer = older.clone();
    let d = newer.data.get_mut("d").unwrap();
    oku_slides_data::test_support::set_cell(
        std::sync::Arc::make_mut(d).table_mut().unwrap(),
        "r2",
        "v",
        oku_slides_data::DataCell::Number(40.0),
    );
    let expected = page_svg(&mut h, newer.clone());
    page_svg(&mut h, older.clone());
    let patch = oku_slides_data::CellPatch::between(&older.data["d"], &newer.data["d"]).unwrap();
    let req = Request::PatchData { slot: 1, id: "d".into() };
    assert_that!(matches!(h.call(&req, &serde_json::to_vec(&patch).unwrap()).0, Response::Ok)).is_true();
    let mut deck = newer;
    deck.data.clear();
    let (resp, _) = h.call(
        &Request::Render {
            slot: 1,
            deck: Box::new(deck),
            assets: vec![],
            data: vec!["d".into()],
            results: vec![],
            lint: false,
        },
        &[],
    );
    let Response::Compiled(header) = resp else { panic!("{resp:?}") };
    let (_, svg) = h.call(&Request::Svg { slot: 1, generation: header.generation, page: 0 }, &[]);
    assert_that!(String::from_utf8(svg).unwrap() == expected).is_true();
    assert_that!(expected.contains("<image")).is_true();
}

/// A worker that said `Hello` with `bases`, its work dir `work`, and a based data's JSON.
fn data_harness(bases: &std::path::Path, work: Option<PathBuf>) -> (Harness, Vec<u8>) {
    let mut h = Harness::with_work(work);
    let hello =
        Request::Hello { version: crate::protocol::PROTOCOL_VERSION, canary: None, bases: Some(bases.to_owned()) };
    assert_that!(matches!(h.call(&hello, &[]).0, Response::Hello { .. })).is_true();
    let data = oku_slides_data::Data {
        name: "sales".into(),
        label: None,
        inline: false,
        source: oku_slides_data::Source::Manual(oku_slides_data::test_support::sized(2, 2)),
    };
    (h, serde_json::to_vec(&data).unwrap())
}

/// → a compaction writing outside the bases and work folders is refused, with or without a
/// work folder, and leaves no file there (t-1690).
#[rstest::rstest]
#[case::without_work_dir(false)]
#[case::with_work_dir(true)]
fn serve_compact_data_out_outside_its_folders_is_refused(#[case] with_work: bool) {
    let bases = tempfile::tempdir().unwrap();
    let work = tempfile::tempdir().unwrap();
    let elsewhere = tempfile::tempdir().unwrap();
    let (mut h, json) = data_harness(bases.path(), with_work.then(|| work.path().to_owned()));
    let out = elsewhere.path().join("compact.parquet");
    let (resp, _) = h.call(&Request::CompactData { base: None, out: out.clone() }, &json);
    assert_that!(matches!(resp, Response::Error { error: oku_slides_render::WireError::Setup { .. } })).is_true();
    assert_that!(out.exists()).is_false();
}

/// → a compaction writes inside the bases folder, or inside the work folder when it has one.
#[rstest::rstest]
#[case::into_bases(false)]
#[case::into_work(true)]
fn serve_compact_data_out_inside_its_folders_is_written(#[case] into_work: bool) {
    let bases = tempfile::tempdir().unwrap();
    let work = tempfile::tempdir().unwrap();
    let (mut h, json) = data_harness(bases.path(), Some(work.path().to_owned()));
    let out = if into_work { work.path() } else { bases.path() }.join("compact.parquet");
    let (resp, _) = h.call(&Request::CompactData { base: None, out: out.clone() }, &json);
    assert_that!(matches!(resp, Response::Compacted { .. })).is_true();
    assert_that!(out.exists()).is_true();
}

/// A deck whose chart `g` reads query data `q` over data `d` of [`bound_chart_deck`].
fn query_chart_deck() -> oku_slides_core::Deck {
    let mut deck = bound_chart_deck("q");
    let q = oku_slides_data::Data {
        name: "top".into(),
        label: None,
        inline: false,
        source: oku_slides_data::Source::Query { sql: "SELECT * FROM ventes".into() },
    };
    deck.data.insert(DataId::try_from("q".to_owned()).unwrap(), std::sync::Arc::new(q));
    deck
}

/// Renders `deck` as the host does, query data `q` reading `result` when there is one.
fn query_page_svg(h: &mut Harness, mut deck: oku_slides_core::Deck, result: Option<&Table>) -> String {
    let mut data = Vec::new();
    for (id, d) in std::mem::take(&mut deck.data) {
        let put = Request::PutData { slot: 1, id: id.as_str().to_owned(), base: None };
        assert_that!(matches!(h.call(&put, &serde_json::to_vec(&*d).unwrap()).0, Response::Ok)).is_true();
        data.push(id.as_str().to_owned());
    }
    let mut results = Vec::new();
    if let Some(table) = result {
        let put = Request::PutResult { slot: 1, id: "q".into(), base: None };
        assert_that!(matches!(h.call(&put, &serde_json::to_vec(table).unwrap()).0, Response::Ok)).is_true();
        results.push("q".to_owned());
    }
    let (resp, _) =
        h.call(&Request::Render { slot: 1, deck: Box::new(deck), assets: vec![], data, results, lint: false }, &[]);
    let Response::Compiled(header) = resp else { panic!("{resp:?}") };
    let (_, svg) = h.call(&Request::Svg { slot: 1, generation: header.generation, page: 0 }, &[]);
    String::from_utf8(svg).unwrap()
}

#[test]
fn serve_query_view_draws_its_put_result_else_failure_frame() {
    let mut h = Harness::new();
    h.call(&Request::OpenSlot { slot: 1, fonts: vec![] }, &[]);
    let set = oku_slides_render::builtin_pack_set().unwrap();
    let packs = set.packs().iter().map(crate::client::wire).collect();
    assert_that!(matches!(h.call(&Request::SetWidgets { slot: 1, packs }, &[]).0, Response::Ok)).is_true();
    let defaults = oku_slides_render::builtin_component_defaults().unwrap();
    let layer = oku_slides_core::tokens::theme_layer(defaults.iter().map(|(ns, d)| (ns, d.clone())), []);
    h.call(&Request::SetTheme { slot: 1, tokens: Some(layer) }, &[]);
    let deck = query_chart_deck();
    let result = deck.data.get("d").and_then(|d| d.table()).cloned().unwrap();
    assert_that!(query_page_svg(&mut h, deck.clone(), Some(&result))).contains("<image");
    assert_that!(query_page_svg(&mut h, deck, None)).does_not_contain("<image");
}

#[test]
fn serve_render_after_drop_data_answers_missing_result() {
    let mut h = Harness::new();
    h.call(&Request::OpenSlot { slot: 1, fonts: vec![] }, &[]);
    let table = query_chart_deck().data.get("d").and_then(|d| d.table()).cloned().unwrap();
    let put = Request::PutResult { slot: 1, id: "q".into(), base: None };
    assert_that!(matches!(h.call(&put, &serde_json::to_vec(&table).unwrap()).0, Response::Ok)).is_true();
    h.call(&Request::DropData { slot: 1, ids: vec!["q".into()] }, &[]);
    let req = Request::Render {
        slot: 1,
        deck: Box::new(fixture_deck()),
        assets: vec![],
        data: vec![],
        results: vec!["q".into()],
        lint: false,
    };
    let (resp, _) = h.call(&req, &[]);
    assert_that!(matches!(resp, Response::MissingData { ref ids } if ids == &["q".to_owned()])).is_true();
}

#[test]
fn serve_put_result_with_base_outside_bases_folder_is_refused() {
    let mut h = Harness::new();
    let bases = tempfile::tempdir().unwrap();
    let elsewhere = tempfile::tempdir().unwrap();
    let hello = Request::Hello {
        version: crate::protocol::PROTOCOL_VERSION,
        canary: None,
        bases: Some(bases.path().to_owned()),
    };
    assert_that!(matches!(h.call(&hello, &[]).0, Response::Hello { .. })).is_true();
    h.call(&Request::OpenSlot { slot: 1, fonts: vec![] }, &[]);
    let (table, _file) = oku_slides_data::test_support::based_table(2, 2);
    let base = Some(elsewhere.path().join("ab.parquet"));
    let (resp, _) = h.call(&Request::PutResult { slot: 1, id: "q".into(), base }, &serde_json::to_vec(&table).unwrap());
    assert_that!(matches!(resp, Response::Error { error: oku_slides_render::WireError::Setup { .. } })).is_true();
}

/// A based table of the years and texts of two steps (`c0`, `c1`, rows `r0`, `r1`), its base
/// file copied into `bases`.
fn based_steps(bases: &std::path::Path) -> (Table, PathBuf) {
    use oku_slides_data::test_support::{fold, set_cell, sized};
    let mut table = sized(2, 2);
    for c in &mut table.columns {
        c.ty = oku_slides_data::ColumnType::Text;
    }
    for (row, year, text) in [("r0", "2019", "Création"), ("r1", "2021", "Premier client")] {
        set_cell(&mut table, row, "c0", oku_slides_data::DataCell::Text(year.into()));
        set_cell(&mut table, row, "c1", oku_slides_data::DataCell::Text(text.into()));
    }
    let (folded, file) = fold(&table);
    let hex = folded.base.as_ref().unwrap().id.hex().to_owned();
    let path = bases.join(format!("{hex}.parquet"));
    std::fs::copy(file.path(), &path).unwrap();
    (folded, path)
}

/// → a render whose list view reads a base answers, in `Compiled`, the base cells it read
/// (t-1813).
#[test]
fn worker_returns_base_cells_of_list_views() {
    let bases = tempfile::tempdir().unwrap();
    let mut h = Harness::new();
    let hello = Request::Hello {
        version: crate::protocol::PROTOCOL_VERSION,
        canary: None,
        bases: Some(bases.path().to_owned()),
    };
    assert_that!(matches!(h.call(&hello, &[]).0, Response::Hello { .. })).is_true();
    h.call(&Request::OpenSlot { slot: 1, fonts: vec![] }, &[]);
    let frise = include_str!("../../../fixtures/widgets/frise-test.typ");
    let frise = oku_slides_render::PackWidgets::new(
        "frise-test",
        crate::test_packs::ns("test"),
        PackKind::Widgets,
        crate::test_packs::files(&[("frise", frise)]),
    )
    .unwrap();
    let set = oku_slides_render::builtin_pack_set().unwrap();
    let packs = set.packs().iter().chain([&frise]).map(crate::client::wire).collect();
    assert_that!(matches!(h.call(&Request::SetWidgets { slot: 1, packs }, &[]).0, Response::Ok)).is_true();
    let defaults = oku_slides_render::builtin_component_defaults().unwrap();
    let layer = oku_slides_core::tokens::theme_layer(defaults.iter().map(|(ns, d)| (ns, d.clone())), []);
    h.call(&Request::SetTheme { slot: 1, tokens: Some(layer) }, &[]);
    let (table, path) = based_steps(bases.path());
    let hex = table.base.as_ref().unwrap().id.hex().to_owned();
    let data = oku_slides_data::Data {
        name: "étapes".into(),
        label: None,
        inline: false,
        source: oku_slides_data::Source::Manual(table),
    };
    let put = Request::PutData { slot: 1, id: "d".into(), base: Some(path) };
    assert_that!(matches!(h.call(&put, &serde_json::to_vec(&data).unwrap()).0, Response::Ok)).is_true();
    let deck = serde_json::json!({
        "version": oku_slides_core::DECK_VERSION,
        "slides": [{ "id": "s", "kind": oku_slides_core::kinds::essentiel::CONTENT, "params": { "blocks": [
            { "id": "f", "kind": "test/frise", "params": { "etapes": { "data": "d", "fields": { "date": "c0", "texte": "c1" } } } }
        ] } }]
    });
    let deck = oku_slides_core::Deck::from_json(&deck.to_string()).unwrap();
    let render = Request::Render {
        slot: 1,
        deck: Box::new(deck),
        assets: vec![],
        data: vec!["d".into()],
        results: vec![],
        lint: false,
    };
    let (resp, _) = h.call(&render, &[]);
    let Response::Compiled(header) = resp else { panic!("{resp:?}") };
    let [cells] = header.base_cells.as_slice() else { panic!("{:?}", header.base_cells) };
    assert_that!(cells.base).is_equal_to(hex);
    let key = |row: &str, column: &str| oku_slides_data::CellKey { row: row.into(), column: column.into() };
    assert_that!(cells.cells.len()).is_equal_to(4);
    assert_that!(cells.cells.get(&key("r1", "c1")))
        .is_equal_to(Some(&oku_slides_data::DataCell::Text("Premier client".into())));
}

/// A pack widget `test/vignettes`: a list whose items show their `img` asset id as a field.
const VIGNETTES: &str = r#"#import "/oku-slides/lib.typ": widget, field, list-item, params as p
#let widget = widget("vignettes", label: "Vignettes",
  params: (items: p.list(label: "Vignettes", item-label: "vignette", min: 0, max: 8,
    item: (img: p.asset()), default: ())),
  (args, ctx) => stack(..args.items.map(e => list-item(ctx, "items", e,
    c => if e.at("img", default: none) == none [—] else { field(c, "img", text(e.img)) }))))
"#;

const VIGNETTE_ASSET: &str = "sha256:cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc";

/// Opens slot 1 with the builtin packs, `test/vignettes` and the default theme, and puts data
/// `d`: one text column `c0` whose row `r0` names [`VIGNETTE_ASSET`].
fn vignettes_slot(h: &mut Harness) {
    h.call(&Request::OpenSlot { slot: 1, fonts: vec![] }, &[]);
    let pack = oku_slides_render::PackWidgets::new(
        "vignettes-test",
        crate::test_packs::ns("test"),
        PackKind::Widgets,
        crate::test_packs::files(&[("vignettes", VIGNETTES)]),
    )
    .unwrap();
    let set = oku_slides_render::builtin_pack_set().unwrap();
    let packs = set.packs().iter().chain([&pack]).map(crate::client::wire).collect();
    assert_that!(matches!(h.call(&Request::SetWidgets { slot: 1, packs }, &[]).0, Response::Ok)).is_true();
    let defaults = oku_slides_render::builtin_component_defaults().unwrap();
    let layer = oku_slides_core::tokens::theme_layer(defaults.iter().map(|(ns, d)| (ns, d.clone())), []);
    h.call(&Request::SetTheme { slot: 1, tokens: Some(layer) }, &[]);
    let mut table = oku_slides_data::test_support::sized(1, 1);
    table.columns[0].ty = oku_slides_data::ColumnType::Text;
    oku_slides_data::test_support::set_cell(
        &mut table,
        "r0",
        "c0",
        oku_slides_data::DataCell::Text(VIGNETTE_ASSET.into()),
    );
    let data = oku_slides_data::Data {
        name: "vignettes".into(),
        label: None,
        inline: false,
        source: oku_slides_data::Source::Manual(table),
    };
    let put = Request::PutData { slot: 1, id: "d".into(), base: None };
    assert_that!(matches!(h.call(&put, &serde_json::to_vec(&data).unwrap()).0, Response::Ok)).is_true();
}

/// Renders, in slot 1, `test/vignettes` bound to data `d`, declaring `assets`.
fn render_vignettes(h: &mut Harness, assets: &[&str]) -> Response {
    let deck = serde_json::json!({
        "version": oku_slides_core::DECK_VERSION,
        "slides": [{ "id": "s", "kind": oku_slides_core::kinds::essentiel::CONTENT, "params": { "blocks": [
            { "id": "v", "kind": "test/vignettes", "params": { "items": { "data": "d", "fields": { "img": "c0" } } } }
        ] } }]
    });
    let deck = oku_slides_core::Deck::from_json(&deck.to_string()).unwrap();
    let assets = assets.iter().map(|a| (*a).to_owned()).collect();
    let render =
        Request::Render { slot: 1, deck: Box::new(deck), assets, data: vec!["d".into()], results: vec![], lint: false };
    h.call(&render, &[]).0
}

/// The bound asset fields a `Compiled` response laid out.
fn img_fields(resp: &Response) -> Vec<String> {
    let Response::Compiled(header) = resp else { panic!("{resp:?}") };
    header.layout.fields.iter().filter(|f| f.field.ends_with("/img")).map(|f| f.field.clone()).collect()
}

/// → a bound list asset field follows the render's declared assets, never the worker's
/// asset cache: absent when undeclared though cached, asked for again once evicted, then
/// rendered (t-1813).
#[test]
fn bound_asset_field_follows_the_declared_assets_not_the_cache() {
    let mut h = Harness::new();
    vignettes_slot(&mut h);
    h.call(&Request::PutAsset { id: VIGNETTE_ASSET.into() }, &[1]);
    assert_that!(img_fields(&render_vignettes(&mut h, &[]))).is_equal_to(Vec::<String>::new());
    // That render declared nothing: the asset was evicted, so declaring it asks for it.
    let resp = render_vignettes(&mut h, &[VIGNETTE_ASSET]);
    let Response::MissingAssets { ids } = resp else { panic!("{resp:?}") };
    assert_that!(ids).is_equal_to(vec![VIGNETTE_ASSET.to_owned()]);
    h.call(&Request::PutAsset { id: VIGNETTE_ASSET.into() }, &[1]);
    assert_that!(img_fields(&render_vignettes(&mut h, &[VIGNETTE_ASSET]))).is_equal_to(vec!["items/r0/img".to_owned()]);
}
