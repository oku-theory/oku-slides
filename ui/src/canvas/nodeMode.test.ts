// When a data node holds its sheet: from the collapse zoom on, while on screen or once shown;
// at any zoom when expanded.

import { describe, expect, test } from "bun:test";
import { COLLAPSE_ZOOM, nodeMode } from "./nodeMode";

describe("nodeMode", () => {
  test("nodeMode_below_threshold_header", () => {
    expect(COLLAPSE_ZOOM).toBe(0.5);
    expect(nodeMode(0.49, true, false, false)).toBe("header");
    // A node once shown still collapses when zoomed out.
    expect(nodeMode(0.49, true, false, true)).toBe("header");
  });

  test("nodeMode_at_threshold_sheet", () => {
    expect(nodeMode(0.5, true, false, false)).toBe("sheet");
    expect(nodeMode(2, true, false, false)).toBe("sheet");
  });

  test("nodeMode_offscreen_header", () => {
    expect(nodeMode(1, false, false, false)).toBe("header");
    // Once shown, it keeps its sheet off screen: its surface and an open editor survive.
    expect(nodeMode(1, false, false, true)).toBe("sheet");
  });

  test("nodeMode_expanded_sheet_at_any_zoom", () => {
    expect(nodeMode(0.1, false, true, false)).toBe("sheet");
    expect(nodeMode(0.1, true, true, true)).toBe("sheet");
  });
});
