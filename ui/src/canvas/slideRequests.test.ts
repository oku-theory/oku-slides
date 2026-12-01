// A slide asked of a deck tab waits until that tab's App takes it.

import { afterEach, describe, expect, test } from "bun:test";
import { onSlideRequest, pruneSlideRequests, requestSlide } from "./slideRequests";

afterEach(() => pruneSlideRequests(new Set()));

describe("slideRequests", () => {
  test("slideRequests_waits_until_taken", () => {
    requestSlide("t-1", "s-2");
    const shown: string[] = [];
    // A listener that cannot take it yet (its snapshot not read) leaves it waiting.
    const stopEarly = onSlideRequest("t-1", () => false);
    stopEarly();
    const stop = onSlideRequest("t-1", (slide) => (shown.push(slide), true));
    stop();
    // Taken once: a later listener gets nothing.
    const again = onSlideRequest("t-1", (slide) => (shown.push(slide), true));
    again();
    expect(shown).toEqual(["s-2"]);
  });

  test("slideRequests_newer_replaces", () => {
    const shown: string[] = [];
    requestSlide("t-1", "s-1");
    requestSlide("t-1", "s-2");
    const stop = onSlideRequest("t-1", (slide) => (shown.push(slide), true));
    requestSlide("t-1", "s-3");
    stop();
    expect(shown).toEqual(["s-2", "s-3"]);
  });

  test("slideRequests are asked per tab and pruned with their tab", () => {
    requestSlide("t-1", "s-1");
    requestSlide("t-2", "s-2");
    pruneSlideRequests(new Set(["t-2"]));
    const shown: string[] = [];
    const stops = ["t-1", "t-2"].map((tab) => onSlideRequest(tab, (slide) => (shown.push(`${tab}:${slide}`), true)));
    stops.forEach((s) => s());
    expect(shown).toEqual(["t-2:s-2"]);
  });

  test("slideRequests a stopped listener is not told", () => {
    const shown: string[] = [];
    const stop = onSlideRequest("t-1", (slide) => (shown.push(slide), true));
    stop();
    requestSlide("t-1", "s-1");
    expect(shown).toEqual([]);
  });
});
