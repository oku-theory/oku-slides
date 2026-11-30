//! t-1875: decks written by app v12 (replica format 8, sources 14) were refused on open since
//! t-1690, whose read dropped each chart's inline `dataset`. They now open: the read keeps the
//! inline `dataset` for the session to lift into deck data, and only formats below 8 or above
//! this app's are refused.

use std::io::Write as _;

use loro::{Container, LoroDoc, LoroMap, LoroMovableList, LoroValue, ValueOrContainer};
use oku_slides_core::{
    DeckReplica, Op, ReplicaErrorKind, SlotRef, SourceBundle, SourceLimits, SourcesErrorKind, Target,
};
use serde_json::json;
use speculoos::prelude::*;

use crate::common;

/// A deck with chart `g`, rewritten as v12's writer stored it: the rows inline, `meta.format`
/// set to `format`.
fn v12_snapshot(format: i64) -> Vec<u8> {
    let mut deck = common::data_deck();
    let element = serde_json::from_value(json!({ "id": "g", "kind": "base/chart", "params": {
        "option": { "data": "d", "xAxis": { "type": "category" }, "series": [{ "type": "bar" }] } } }))
    .unwrap_or_else(|e| panic!("{e}"));
    let slot = SlotRef { owner: Target { slide: "s".into(), element: None }, param: "blocks".into() };
    Op::AddElement { slot, index: None, defaults: false, element }
        .apply(&mut deck, &common::registry())
        .unwrap_or_else(|e| panic!("{e}"));
    let replica = DeckReplica::new(&deck, common::shared()).unwrap_or_else(|e| panic!("{e:?}"));
    let doc = LoroDoc::new();
    doc.import(&replica.snapshot().unwrap_or_else(|e| panic!("{e:?}"))).unwrap_or_else(|e| panic!("{e}"));
    let option = chart_option(&doc);
    option.delete("data").unwrap_or_else(|e| panic!("{e}"));
    // v12's `dataset`: column ids, then rows `{id, cells}` keyed by column id, the header first.
    let dataset = option.insert_container("dataset", LoroMap::new()).unwrap_or_else(|e| panic!("{e}"));
    let columns = dataset.insert_container("columns", LoroMovableList::new()).unwrap_or_else(|e| panic!("{e}"));
    for id in ["c0", "c1"] {
        columns.push(id).unwrap_or_else(|e| panic!("{e}"));
    }
    let rows = dataset.insert_container("rows", LoroMovableList::new()).unwrap_or_else(|e| panic!("{e}"));
    let header = (LoroValue::from("Month"), LoroValue::from("Sales"));
    for (id, (month, sales)) in [("r0", header), ("r1", (LoroValue::from("Jan"), LoroValue::from(3_i64)))] {
        let row = rows.push_container(LoroMap::new()).unwrap_or_else(|e| panic!("{e}"));
        row.insert("id", id).unwrap_or_else(|e| panic!("{e}"));
        let cells = row.insert_container("cells", LoroMap::new()).unwrap_or_else(|e| panic!("{e}"));
        for (column, value) in [("c0", month), ("c1", sales)] {
            cells.insert(column, value).unwrap_or_else(|e| panic!("{e}"));
        }
    }
    doc.get_map("meta").insert("format", format).unwrap_or_else(|e| panic!("{e}"));
    doc.commit();
    doc.export(loro::ExportMode::Snapshot).unwrap_or_else(|e| panic!("{e}"))
}

/// The `option` map of chart `g` in the deck tree.
fn chart_option(doc: &LoroDoc) -> LoroMap {
    let Some(ValueOrContainer::Container(Container::Tree(tree))) = doc.get_map("deck").get("slides") else {
        panic!("no deck tree")
    };
    let map = |v: Option<ValueOrContainer>| match v {
        Some(ValueOrContainer::Container(Container::Map(m))) => m,
        other => panic!("not a map: {other:?}"),
    };
    let node = tree
        .nodes()
        .into_iter()
        .find(|&n| {
            let meta = tree.get_meta(n).unwrap_or_else(|e| panic!("{e}"));
            matches!(meta.get("id"), Some(ValueOrContainer::Value(v)) if v.as_string().is_some_and(|s| &**s == "g"))
        })
        .unwrap_or_else(|| panic!("no chart g"));
    map(map(tree.get_meta(node).unwrap_or_else(|e| panic!("{e}")).get("params")).get("option"))
}

#[test]
fn v12_replica_opens_with_its_inline_chart_data() {
    let (replica, (deck, issues)) =
        DeckReplica::from_snapshot(&v12_snapshot(8), 1 << 24, common::shared()).unwrap_or_else(|e| panic!("{e:?}"));
    assert_that!(replica.needs_upgrade()).is_true();
    assert_that!(issues).is_empty();
    let chart = deck.slides[0].locate("g").unwrap_or_else(|| panic!("no chart g")).element;
    let option = chart.params.value("option").unwrap_or_else(|| panic!("no option"));
    assert_that!(option["dataset"]).is_equal_to(json!({
        "columns": ["c0", "c1"],
        "ids": ["r0", "r1"],
        "source": [["Month", "Sales"], ["Jan", 3]]
    }));
}

/// Format 7 (before app v12) is refused as unsupported; a format above this app's asks for an
/// update.
#[rstest::rstest]
#[case::before_v12(7, ReplicaErrorKind::UnsupportedVersion)]
#[case::newer(13, ReplicaErrorKind::NewerVersion)]
fn replica_outside_the_read_formats_is_refused(#[case] format: i64, #[case] kind: ReplicaErrorKind) {
    let err =
        DeckReplica::from_snapshot(&v12_snapshot(format), 1 << 24, common::shared()).map(|_| ()).map_err(|e| e.kind());
    assert_that!(err).is_equal_to(Err(kind));
}

/// A sources zip holding `snapshot` under manifest `version`.
fn sources_zip(version: u32, snapshot: Vec<u8>) -> Vec<u8> {
    let mut bytes = Vec::new();
    {
        let mut zip = zip::ZipWriter::new(std::io::Cursor::new(&mut bytes));
        let options = zip::write::SimpleFileOptions::default();
        let manifest = format!(r#"{{"format":"oku-slides-sources","version":{version}}}"#);
        for (name, data) in [("manifest.json", manifest.into_bytes()), ("deck.loro", snapshot)] {
            zip.start_file(name, options).unwrap_or_else(|e| panic!("{e}"));
            zip.write_all(&data).unwrap_or_else(|e| panic!("{e}"));
        }
        zip.finish().unwrap_or_else(|e| panic!("{e}"));
    }
    bytes
}

/// A v12 file (sources 14) opens, as does a format-8 replica under the current manifest;
/// sources 13 are not a file this app reads, and sources 19 come from a newer app.
#[rstest::rstest]
#[case::v12_file(14, Ok(()))]
#[case::relabelled(18, Ok(()))]
#[case::before_v12(13, Err(SourcesErrorKind::NotSources))]
#[case::newer(19, Err(SourcesErrorKind::UnsupportedVersion))]
fn v12_sources_zip_opens(#[case] version: u32, #[case] expected: Result<(), SourcesErrorKind>) {
    let limits = SourceLimits { replica_bytes: 1 << 24, total_bytes: 1 << 26, compact_after_secs: 0 };
    let zip = sources_zip(version, v12_snapshot(8));
    let got = SourceBundle::from_zip(&zip, limits, common::shared()).map(|_| ()).map_err(|e| e.kind());
    assert_that!(got).is_equal_to(expected);
}
