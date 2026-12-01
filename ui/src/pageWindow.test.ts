// A browser page's window: the one `?window=<label>` names, else the first; and the page a data
// canvas opens in, since every page shows one window.

import { describe, expect, spyOn, test } from "bun:test";
import type { TabInfo, WorkspaceView } from "./api";
import { openCanvasPage, webWindowLabel } from "./pageWindow";

const tabOf = (id: string, document: TabInfo["document"]) =>
  ({ id, title: id, dirty: false, dirty_revision: null, pristine: false, theme: null, document, created: null }) as TabInfo;
const DECK = tabOf("t-1", { kind: "deck", path: null, deck_uid: null });
const DECK_2 = tabOf("t-2", { kind: "deck", path: null, deck_uid: null });
const CANVAS = tabOf("t-3", { kind: "data_canvas", deck_tab: "t-1" });
const CANVAS_2 = tabOf("t-4", { kind: "data_canvas", deck_tab: "t-2" });
/** Deck tabs `t-1` in `main` and `t-2` in `w-5`; t-1's canvas in `w-2`, t-2's beside it in `w-5`. */
const VIEW: WorkspaceView = {
  generation: 4, focused: "main", agent_detached: false, import_picks: [],
  windows: [
    { label: "main", active: "t-1", tabs: [DECK] },
    { label: "w-2", active: "t-3", tabs: [CANVAS] },
    { label: "w-5", active: "t-4", tabs: [DECK_2, CANVAS_2] },
  ],
};

describe("webWindowLabel", () => {
  test("webWindowLabel_param_naming_a_window_is_that_window", () => {
    expect(webWindowLabel(VIEW, "?window=w-2")).toBe("w-2");
  });

  test("webWindowLabel_without_param_is_the_first_window", () => {
    expect(webWindowLabel(VIEW, "")).toBe("main");
  });

  test("webWindowLabel_unknown_label_is_the_first_window", () => {
    expect(webWindowLabel(VIEW, "?window=w-9")).toBe("main");
    expect(webWindowLabel(VIEW, "?window=agent")).toBe("main");
  });
});

describe("openCanvasPage", () => {
  test("openCanvasPage_opens_the_canvas_window_page_once", () => {
    const opened: string[] = [];
    openCanvasPage(VIEW, "t-1", "main", (url) => void opened.push(url));
    expect(opened).toEqual(["?window=w-2"]);
  });

  test("openCanvasPage_canvas_in_own_window_opens_nothing", () => {
    const opened: string[] = [];
    openCanvasPage(VIEW, "t-2", "w-5", (url) => void opened.push(url));
    expect(opened).toEqual([]);
  });

  test("openCanvasPage_without_the_canvas_in_the_view_opens_nothing_and_says_so", () => {
    const error = spyOn(console, "error").mockImplementation(() => {});
    try {
      const opened: string[] = [];
      openCanvasPage(VIEW, "t-9", "main", (url) => void opened.push(url));
      expect(opened).toEqual([]);
      expect(error).toHaveBeenCalledTimes(1);
    } finally {
      error.mockRestore();
    }
  });
});
