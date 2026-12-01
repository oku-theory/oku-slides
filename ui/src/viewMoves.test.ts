// The web build's view refresh, on every page: the dev server's `workspace` ping and any tab's
// mcp `changed` make it reread the view.

import { afterEach, beforeEach, describe, expect, test } from "bun:test";
import { subscribeViewMoves } from "./viewMoves";

class FakeSource {
  static last: FakeSource;
  readonly handlers = new Map<string, (e: { data?: string }) => void>();
  closed = false;
  constructor(readonly url: string) {
    FakeSource.last = this;
  }
  addEventListener(name: string, f: (e: { data?: string }) => void) {
    this.handlers.set(name, f);
  }
  close() {
    this.closed = true;
  }
  emit(name: string, data?: string) {
    this.handlers.get(name)?.({ data });
  }
}

const original = globalThis.EventSource;
beforeEach(() => {
  globalThis.EventSource = FakeSource as unknown as typeof EventSource;
});
afterEach(() => {
  globalThis.EventSource = original;
});

/** Subscribes, counting the rereads asked. */
function counted() {
  const moves = { count: 0 };
  const stop = subscribeViewMoves("/api/events", () => moves.count++);
  return { moves, stop, source: FakeSource.last };
}

describe("subscribeViewMoves", () => {
  test("viewMoves_rereads_on_workspace_ping", () => {
    const { moves, source } = counted();
    source.emit("workspace", "{}");
    expect(source.url).toBe("/api/events");
    expect(moves.count).toBe(1);
  });

  test("viewMoves_rereads_on_results_landing_in_any_tab", () => {
    const { moves, source } = counted();
    // What serve.rs `results_landed` sends to the owner tab: a canvas page holds no App of it.
    source.emit("mcp", JSON.stringify({ tab: "t-1", event: { kind: "changed" } }));
    source.emit("mcp", JSON.stringify({ tab: "t-7", event: { kind: "changed" } }));
    expect(moves.count).toBe(2);
  });

  test("viewMoves ignores the other mcp events and unreadable ones", () => {
    const { moves, source } = counted();
    source.emit("mcp", JSON.stringify({ tab: "t-1", event: { kind: "focus", slide: "s-1" } }));
    source.emit("mcp", "{not json");
    source.emit("mcp", JSON.stringify({ event: { kind: "changed" } }));
    source.emit("agent", JSON.stringify({ tab: "t-1", event: { kind: "status", state: "idle" } }));
    expect(moves.count).toBe(0);
  });

  test("viewMoves rereads after a reconnection, which may have missed a ping", () => {
    const { moves, source } = counted();
    source.emit("open");
    expect(moves.count).toBe(1);
  });

  test("viewMoves stops by closing its stream", () => {
    const { stop, source } = counted();
    stop();
    expect(source.closed).toBe(true);
  });
});
