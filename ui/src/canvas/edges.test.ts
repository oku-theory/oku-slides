// How a read edge is drawn: solid, dashed and labeled at a version, red into a failed query.

import { describe, expect, test } from "bun:test";
import { t } from "../i18n";
import { dataNode, queryNode } from "../test/dataGraph";
import { edgeStyle } from "./edges";

const Q = queryNode("q");

describe("edgeStyle", () => {
  test("edgeStyle_tag_dashed_labeled", () => {
    expect(edgeStyle({ from: "a", to: "q", at: { kind: "tag", name: "v1" } }, Q)).toEqual({ dashed: true, label: "v1", failed: false });
  });

  test("edgeStyle_previous_label", () => {
    expect(edgeStyle({ from: "a", to: "q", at: { kind: "previous" } }, Q)).toEqual({
      dashed: true, label: t("ui-data-canvas-previous"), failed: false,
    });
  });

  test("edgeStyle_failed_target_red", () => {
    expect(edgeStyle({ from: "a", to: "q", at: null }, queryNode("q", { state: "failed" }))).toEqual({ dashed: false, label: null, failed: true });
  });

  test("edgeStyle a current read is solid and unlabeled", () => {
    expect(edgeStyle({ from: "a", to: "m", at: null }, dataNode("m"))).toEqual({ dashed: false, label: null, failed: false });
  });
});
