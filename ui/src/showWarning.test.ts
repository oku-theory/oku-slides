// Where a deck warning points, among the snapshot's slides.

import { expect, test } from "bun:test";
import type { SlideSummary } from "./api";
import { showWarning } from "./showWarning";

const [s1, s2]: SlideSummary[] = [
  { id: "s1", kind: "content", title: "Intro", page: 1, hash: "h1" },
  { id: "s2", kind: "content", title: null, page: 2, hash: "h2" },
];
const slides = new Map([s1, s2].map((s) => [s.id, s]));

test("showWarning unanchored warning returns null", () => {
  expect(showWarning(slides, { slide: null, element: null, text: "x" })).toBeNull();
});

test("showWarning slide gone returns null", () => {
  expect(showWarning(slides, { slide: "s9", element: "e1", text: "x" })).toBeNull();
});

test("showWarning element warning returns slide and element", () => {
  expect(showWarning(slides, { slide: "s2", element: "e1", text: "x" })).toEqual({ slide: s2, element: "e1" });
});

test("showWarning slide warning returns null element", () => {
  expect(showWarning(slides, { slide: "s1", element: null, text: "x" })).toEqual({ slide: s1, element: null });
});
