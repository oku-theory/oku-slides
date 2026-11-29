import { describe, expect, test } from "bun:test";
import { pageTitle } from "./pageTitle";

describe("pageTitle", () => {
  test("pageTitle header title kept and body untouched", () => {
    expect(pageTitle("Brief", "Intro.\n", "brief.md")).toEqual({ title: "Brief", body: "Intro.\n" });
  });

  test("pageTitle body h1 equal to header title dropped", () => {
    expect(pageTitle("Brief", "# Brief\n\nIntro.\n", "brief.md")).toEqual({ title: "Brief", body: "\nIntro.\n" });
  });

  test("pageTitle body h1 other than header title kept", () => {
    expect(pageTitle("Brief", "# Intention\n\nIntro.", "brief.md")).toEqual({ title: "Brief", body: "# Intention\n\nIntro." });
  });

  test("pageTitle untitled leading h1 becomes title", () => {
    expect(pageTitle(null, "\n  # Index de la base #\nText", "index.md")).toEqual({ title: "Index de la base", body: "Text" });
  });

  test("pageTitle untitled without h1 falls back to name", () => {
    expect(pageTitle(null, "## Sub\nText", "log.md")).toEqual({ title: "log.md", body: "## Sub\nText" });
  });

  test("pageTitle h1 with inline markup stays in body", () => {
    expect(pageTitle(null, "# The *big* plan\n", "plan.md")).toEqual({ title: "plan.md", body: "# The *big* plan\n" });
  });

  test("pageTitle h1 not first block stays in body", () => {
    expect(pageTitle(null, "Intro\n# Title\n", "a.md")).toEqual({ title: "a.md", body: "Intro\n# Title\n" });
  });

  test("pageTitle crlf body h1 equal to header title dropped", () => {
    expect(pageTitle("Brief", "\r\n# Brief\r\nText", "a.md")).toEqual({ title: "Brief", body: "Text" });
  });

  test("pageTitle closing hashes only empty h1 stays in body", () => {
    expect(pageTitle(null, "# #\nText", "a.md")).toEqual({ title: "a.md", body: "# #\nText" });
  });

  test("pageTitle empty h1 stays in body", () => {
    expect(pageTitle(null, "#\nText", "a.md")).toEqual({ title: "a.md", body: "#\nText" });
  });
});
