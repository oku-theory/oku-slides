// A slide node clicked in the data canvas: the owner deck tab is focused, then the window holding
// it is asked over the link to show the slide.

import { afterEach, describe, expect, spyOn, test } from "bun:test";
import { workspace, type TabInfo, type WorkspaceView } from "../api";
import type { LinkMessage } from "../agent/link";
import { memoryTransport } from "../test/link";
import { t } from "../i18n";
import { receiveShowSlide, revealSlide } from "./revealSlide";
import { onSlideRequest, pruneSlideRequests } from "./slideRequests";

const tabOf = (id: string, document: TabInfo["document"]) =>
  ({ id, title: id, dirty: false, dirty_revision: null, pristine: false, theme: null, document, created: null }) as TabInfo;
const DECK = tabOf("t-1", { kind: "deck", path: null, deck_uid: null });
const CANVAS = tabOf("t-3", { kind: "data_canvas", deck_tab: "t-1" });
const HELP = tabOf("t-5", { kind: "help", locale: "en" });
/** Deck tab `t-1` and help tab `t-5` in `main`, the canvas `t-3` in `w-2`. */
const VIEW: WorkspaceView = {
  generation: 4, focused: "main", agent_detached: false, import_picks: [],
  windows: [{ label: "main", active: "t-1", tabs: [DECK, HELP] }, { label: "w-2", active: "t-3", tabs: [CANVAS] }],
};
const run = (p: Promise<WorkspaceView>) => p.catch(() => null);

/** The slides asked of tab `tab` so far, taken by a listener. */
function asked(tab: string): string[] {
  const got: string[] = [];
  onSlideRequest(tab, (slide) => (got.push(slide), true))();
  return got;
}

afterEach(() => pruneSlideRequests(new Set()));

describe("revealSlide", () => {
  test("revealSlide_focuses_then_sends_show_slide", async () => {
    const focus = spyOn(workspace, "focusTab").mockResolvedValue(VIEW);
    try {
      const transport = memoryTransport();
      await revealSlide("t-1", "s-2", run, transport);
      expect(focus.mock.calls).toEqual([["t-1"]]);
      expect(transport.sent).toEqual([{ to: "main", kind: "show-slide", window: "main", tab: "t-1", slide: "s-2" }]);
    } finally {
      focus.mockRestore();
    }
  });

  test("revealSlide_refused_sends_nothing", async () => {
    const focus = spyOn(workspace, "focusTab").mockRejectedValue(new Error("refused"));
    try {
      const transport = memoryTransport();
      await revealSlide("t-1", "s-2", run, transport);
      expect(transport.sent).toEqual([]);
    } finally {
      focus.mockRestore();
    }
  });

  test("revealSlide without the owner in the view fails, localized", async () => {
    const focus = spyOn(workspace, "focusTab").mockResolvedValue({ ...VIEW, windows: [VIEW.windows[1]] });
    const log = spyOn(console, "error").mockImplementation(() => {});
    try {
      const transport = memoryTransport();
      await expect(revealSlide("t-1", "s-2", run, transport)).rejects.toThrow(t("ui-data-canvas-reveal-failed"));
      expect(transport.sent).toEqual([]);
    } finally {
      focus.mockRestore();
      log.mockRestore();
    }
  });
});

describe("receiveShowSlide", () => {
  const show = (window: string, tab: string): LinkMessage => ({ to: "main", kind: "show-slide", window, tab, slide: "s-2" });

  test("show_slide_ignored_for_other_window_or_unheld_tab", () => {
    // Another window's message, a tab this window does not hold, a held tab that is no deck tab.
    receiveShowSlide(show("w-2", "t-3"), "main", VIEW);
    receiveShowSlide(show("main", "t-3"), "main", VIEW);
    receiveShowSlide(show("main", "t-5"), "main", VIEW);
    receiveShowSlide(show("main", "t-9"), "main", VIEW);
    expect(["t-1", "t-3", "t-5", "t-9"].map(asked)).toEqual([[], [], [], []]);
  });

  test("show_slide for a deck tab of this window requests the slide", () => {
    receiveShowSlide(show("main", "t-1"), "main", VIEW);
    expect(asked("t-1")).toEqual(["s-2"]);
  });

  test("show_slide ignores the other link messages", () => {
    receiveShowSlide({ to: "main", kind: "knowledge-file", window: "main", tab: "t-1", file: "0123456789abcdef0123456789abcdef" }, "main", VIEW);
    expect(asked("t-1")).toEqual([]);
  });
});
