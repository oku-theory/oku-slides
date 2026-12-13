import { describe, expect, test } from "bun:test";

import { fontStack } from "./appearance";

describe("fontStack", () => {
  test("fontStack plain family lists its variable face first", () => {
    expect(fontStack(["inter"], "serif")).toBe('"Inter Variable", "Inter", serif');
  });

  test("fontStack optical size family reaches the variable face of its base family", () => {
    // Typst names the shipped Newsreader files "Newsreader 16pt"; the UI's face is "Newsreader Variable".
    expect(fontStack(["Newsreader 16pt", "Libertinus Serif"], "Georgia, serif")).toBe(
      '"Newsreader Variable", "Newsreader 16pt", "Libertinus Serif Variable", "Libertinus Serif", Georgia, serif',
    );
  });
});
