// La fenêtre de l'agent : le fil, le brouillon et la dictée de l'onglet au premier plan.

import { afterEach, describe, expect, spyOn, test } from "bun:test";
import "./test/dom";
import { memoryTransport } from "./test/link";
import type { Snapshot, Surface } from "./api";
import type { SttStatus } from "./voiceApi";
import { workspace } from "./api";
import { stt } from "./voiceApi";
import { CATALOG_ID } from "./a2ui/catalog";
import type { HostHandlers } from "./agent/events";
import type { LinkContext } from "./agent/link";
import type { AgentWindowHost } from "./AgentWindow";

const { act, createElement } = await import("react");
const { createRoot } = await import("react-dom/client");
const { AgentWindowFor, AgentWindowView } = await import("./AgentWindow");
const { expectIconOnly } = await import("./test/iconOnly");

let cleanup: (() => Promise<void>) | null = null;
afterEach(async () => {
  await cleanup?.();
  cleanup = null;
});

const SNAP = { title: "Deck", slides: [], read_only: false } as unknown as Snapshot;
const PAPIER = {
  scheme: "light", slide: { bg: "#fffdf9", ink: "#2e2b26" }, app: { desk: "#ece8e0" },
  variants: {}, metrics: {}, font_display: [], font_body: [], chart_palette: [],
};
const READ_ONLY = { title: "Aide", slides: [], read_only: true } as unknown as Snapshot;
const UI = { slide: "s1", element: null, field: null, editing: false, widget: null };
const ctx = (over: Partial<LinkContext> = {}): LinkContext => ({ editing: false, ui: UI, staged: null, keysOff: false, look: "", ...over });
const sheetOn = (id: string): Surface => ({ id, place: "sheet", live: true, question: false, anchor: { slide: "s1", owner: "e1" }, messages: [] });

function fakeHost(snapshot: Snapshot = SNAP) {
  const calls: string[] = [];
  let handlers: HostHandlers | null = null;
  let closing: () => void = () => {};
  const host = {
    agent: {
      follow: async () => void calls.push("follow"),
      resync: async () => void calls.push("resync"),
      setDraft: async () => {},
      prompt: async () => {},
      cancel: async () => {},
      newConversation: async () => {},
      surfaceAction: async () => {},
      showSettings: async () => void calls.push("showSettings"),
    },
    api: { snapshot: async () => snapshot, svg: async () => "<svg/>" },
    subscribe: (_tab: string, h: HostHandlers) => ((handlers = h), () => {}),
    focusSelf: () => void calls.push("focus"),
    onCloseRequested: (cb: () => void) => ((closing = cb), () => {}),
    attach: async () => void calls.push("attach"),
  } satisfies Partial<Record<keyof AgentWindowHost, unknown>>;
  return { host: host as unknown as AgentWindowHost, calls, handlers: () => handlers!, close: () => closing() };
}

async function mountWindow(snapshot?: Snapshot) {
  const transport = memoryTransport();
  const h = fakeHost(snapshot);
  const el = document.createElement("div");
  const root = createRoot(el);
  await act(async () => root.render(createElement(AgentWindowFor, { tab: "t-1", transport, host: h.host })));
  cleanup = async () => act(async () => root.unmount());
  const ready = () => act(async () => h.handlers().onReady?.());
  const send = (m: Parameters<typeof transport.send>[0]) => act(async () => transport.send(m));
  return { ...h, transport, el, ready, send };
}

describe("AgentWindow", () => {
  test("AgentWindow l'instantané relu applique l'apparence du deck", async () => {
    document.documentElement.style.removeProperty("--app-desk");
    const m = await mountWindow({ ...SNAP, appearance: PAPIER } as Snapshot);
    await m.send({ to: "agent", kind: "context", tab: "t-1", context: ctx() });
    await act(async () => new Promise((r) => setTimeout(r, 600)));
    expect(document.documentElement.style.getPropertyValue("--app-desk")).toBe("#ece8e0");
  });

  test("AgentWindow abonnée : demande follow", async () => {
    const m = await mountWindow();
    await m.ready();
    expect(m.calls.filter((c) => c === "follow")).toHaveLength(1);
  });

  test("AgentWindow abonnée : ne demande jamais resync", async () => {
    const m = await mountWindow();
    await m.ready();
    expect(m.calls).not.toContain("resync");
  });

  test("AgentWindow dit hello une seule fois, écoute du canal en place", async () => {
    const m = await mountWindow();
    expect(m.transport.sent.filter((x) => x.kind === "hello")).toEqual([{ to: "main", kind: "hello", tab: "t-1" }]);
    expect(m.transport.listeners()).toBeGreaterThan(0);
  });

  test("AgentWindow le contexte d'un autre onglet est ignoré", async () => {
    const m = await mountWindow();
    await m.send({ to: "agent", kind: "context", tab: "t-1", context: ctx({ staged: "sheet-1" }) });
    await m.send({ to: "agent", kind: "context", tab: "t-2", context: ctx() });
    await act(async () => m.handlers().onMcp({ kind: "surfaces", list: [sheetOn("sheet-1")] }));
    expect(m.el.querySelector('[data-surface-id="sheet-1"]')).toBeNull();
  });

  test("AgentWindow une fiche non posée sur la scène est rendue dans le fil", async () => {
    const m = await mountWindow();
    await m.send({ to: "agent", kind: "context", tab: "t-1", context: ctx() });
    await act(async () => m.handlers().onMcp({ kind: "surfaces", list: [sheetOn("sheet-1")] }));
    expect(m.el.querySelector('[data-surface-id="sheet-1"]')).not.toBeNull();
  });

  test("AgentWindow la fiche posée sur la scène n'est pas rendue dans le fil", async () => {
    const m = await mountWindow();
    await m.send({ to: "agent", kind: "context", tab: "t-1", context: ctx({ staged: "sheet-1" }) });
    await act(async () => m.handlers().onMcp({ kind: "surfaces", list: [sheetOn("sheet-1")] }));
    expect(m.el.querySelector('[data-surface-id="sheet-1"]')).toBeNull();
  });

  test("AgentWindow ⌘K relayé met la fenêtre devant", async () => {
    const m = await mountWindow();
    await m.send({ to: "agent", kind: "shortcut", tab: "t-1", key: "type" });
    expect(m.calls).toContain("focus");
  });

  test("AgentWindow bouton rattacher : rattache l'agent", async () => {
    const m = await mountWindow();
    await act(async () => (m.el.querySelector(".agent-attach") as HTMLButtonElement).click());
    expect(m.calls).toContain("attach");
  });

  test("AgentWindow onglet en lecture seule : état vide", async () => {
    const m = await mountWindow(READ_ONLY);
    await m.ready();
    expect(m.el.querySelector(".agent-window-empty")).not.toBeNull();
  });

  test("AgentWindow onglet en lecture seule : le bouton rattacher reste, icône seule", async () => {
    const m = await mountWindow(READ_ONLY);
    await m.ready();
    expectIconOnly(m.el.querySelector(".agent-attach"));
  });

  test("AgentWindow onglet en lecture seule : la dictée reste", async () => {
    const m = await mountWindow(READ_ONLY);
    await m.ready();
    expect(m.el.querySelector(".device")).not.toBeNull();
  });

  /** Un moteur de dictée au repos (le bouton des réglages n'existe qu'avec un état reçu). */
  const idleStt = () =>
    spyOn(stt, "status").mockImplementation(() =>
      Promise.resolve({
        state: "idle",
        config: { model: "parakeet", language: null, auto_stop: false, silence: 2, api: { url: "https://api.openai.com/v1", model: "gpt-4o-transcribe", key_env: "OPENAI_API_KEY", api_version: "", headers: [] }, hands_free: false, read_aloud: null, speech: { voice: null, rate: 1, in_presentation: false, barge_in: true } },
        models: [{ id: "parakeet", label: "Parakeet", size: 1, installed: true, available: true }],
        download: null, level: 0, speaking: false, committed: "", partial: "", detected: null,
        stop_in: null, text: null, seq: 0, seconds: 0, error: null, api_missing: null, suspended: false,
      } as SttStatus),
    );
  /** Le ⚙ de la dictée, une fois la fenêtre prête et l'état de la dictée reçu ; `null` s'il manque. */
  const gearOf = async (m: Awaited<ReturnType<typeof mountWindow>>) => {
    await m.ready();
    await act(async () => new Promise((r) => setTimeout(r, 0)));
    return m.el.querySelector('[aria-label="ui-dictation-settings"]') as HTMLButtonElement | null;
  };
  /** Clique le ⚙ de la dictée, qui doit exister. */
  const openSettings = async (m: Awaited<ReturnType<typeof mountWindow>>) => {
    const gear = await gearOf(m);
    expect(gear).not.toBeNull();
    await act(async () => gear!.click());
  };

  test("AgentWindow gear asks the host for the settings box", async () => {
    const spy = idleStt();
    try {
      const m = await mountWindow();
      await openSettings(m);
      expect(m.calls.filter((c) => c === "showSettings")).toHaveLength(1);
    } finally {
      spy.mockRestore();
    }
  });

  test("AgentWindow read-only tab shows no gear", async () => {
    const spy = idleStt();
    try {
      const m = await mountWindow(READ_ONLY);
      expect(await gearOf(m)).toBeNull();
    } finally {
      spy.mockRestore();
    }
  });

  test("AgentWindowView sans vue reçue : chargement", async () => {
    const el = document.createElement("div");
    const root = createRoot(el);
    await act(async () => root.render(createElement(AgentWindowView, { view: null })));
    cleanup = async () => act(async () => root.unmount());
    expect(el.querySelector(".agent-window-loading")).not.toBeNull();
  });

  test("AgentWindowView sans onglet suivi : état vide", async () => {
    const el = document.createElement("div");
    const root = createRoot(el);
    const view = { generation: 1, focused: "w-9", agent_detached: true, import_picks: [], windows: [] };
    await act(async () => root.render(createElement(AgentWindowView, { view })));
    cleanup = async () => act(async () => root.unmount());
    expect(el.querySelector(".agent-window-empty")).not.toBeNull();
  });

  /** La page entière avec un hôte de fermeture à la main. */
  async function mountView(view: Parameters<typeof AgentWindowView>[0]["view"]) {
    const calls: string[] = [];
    let closing: () => void = () => {};
    let quitting: (ms: number) => Promise<void> = async () => {};
    const close = {
      onCloseRequested: (cb: () => void) => ((closing = cb), () => {}),
      attach: async () => void calls.push("attach"),
      onQuitRequested: (work: (ms: number) => Promise<void>) => ((quitting = work), () => {}),
    };
    const el = document.createElement("div");
    const root = createRoot(el);
    await act(async () => root.render(createElement(AgentWindowView, { view, close })));
    cleanup = async () => act(async () => root.unmount());
    return { el, calls, closeWindow: () => act(async () => closing()), quit: () => act(async () => quitting(3000)) };
  }

  test("AgentWindowView loading: a quit request settles without attaching the agent", async () => {
    const m = await mountView(null);
    await m.quit();
    expect(m.calls).toEqual([]);
  });

  test("AgentWindowView chargement : la fermeture système rattache l'agent", async () => {
    const m = await mountView(null);
    await m.closeWindow();
    expect(m.calls).toEqual(["attach"]);
  });

  test("AgentWindowView sans onglet suivi : la fermeture système rattache l'agent", async () => {
    const m = await mountView({ generation: 1, focused: "w-9", agent_detached: true, import_picks: [], windows: [] });
    await m.closeWindow();
    expect(m.calls).toEqual(["attach"]);
  });

  test("AgentWindowView chargement : bouton rattacher, icône seule", async () => {
    const m = await mountView(null);
    expectIconOnly(m.el.querySelector(".agent-attach"));
    await act(async () => (m.el.querySelector(".agent-attach") as HTMLButtonElement).click());
    expect(m.calls).toEqual(["attach"]);
  });

  test("AgentWindowView sans onglet suivi : bouton rattacher présent", async () => {
    const m = await mountView({ generation: 1, focused: "w-9", agent_detached: true, import_picks: [], windows: [] });
    expectIconOnly(m.el.querySelector(".agent-attach"));
  });

  test("AgentWindow an open_pack action on the packs panel opens the pack in its tab", async () => {
    const id = "2a7d4c91-5e3b-4f08-b6a1-8c9e0d1f2a31";
    const open = spyOn(workspace, "openPack").mockResolvedValue({} as never);
    try {
      const m = await mountWindow();
      await m.send({ to: "agent", kind: "context", tab: "t-1", context: ctx() });
      const packs: Surface = {
        id: "host-packs", place: "thread", live: true, question: false,
        messages: [
          { version: "v0.9", createSurface: { surfaceId: "host-packs", catalogId: CATALOG_ID } },
          { version: "v0.9", updateComponents: { surfaceId: "host-packs", components: [
            { id: "root", component: "Button", label: "Ouvrir", action: { event: { name: "open_pack", context: { pack: id } } } },
          ] } },
        ] as unknown as Surface["messages"],
      };
      await act(async () => m.handlers().onMcp({ kind: "surfaces", list: [packs] }));
      await act(async () => m.el.querySelector<HTMLButtonElement>('[data-surface-id="host-packs"] button')?.click());
      expect(open.mock.calls).toEqual([["t-1", id, null]]);
    } finally {
      open.mockRestore();
    }
  });
  test("AgentWindow a receipt's trace is sent to the main window as reveal", async () => {
    const m = await mountWindow();
    await m.send({ to: "agent", kind: "context", tab: "t-1", context: ctx() });
    const receipt: Surface = {
      id: "report-4", place: "thread", live: false, question: false,
      messages: [
        { version: "v0.9", createSurface: { surfaceId: "report-4", catalogId: CATALOG_ID } },
        { version: "v0.9", updateComponents: { surfaceId: "report-4", components: [
          { id: "root", component: "Button", label: "Ventes", action: { event: { name: "trace", context: { slide: "s1", element: "e1", pane: true } } } },
        ] } },
      ] as unknown as Surface["messages"],
    };
    await act(async () => m.handlers().onMcp({ kind: "surfaces", list: [receipt] }));
    await act(async () => m.el.querySelector<HTMLButtonElement>('[data-surface-id="report-4"] button')?.click());
    expect(m.transport.sent).toContainEqual({ to: "main", kind: "reveal", tab: "t-1", target: { slide: "s1", element: "e1", pane: true } });
  });
  test("AgentWindow a receipt's knowledge chip is sent to the main window as open-knowledge", async () => {
    const m = await mountWindow();
    await m.send({ to: "agent", kind: "context", tab: "t-1", context: ctx() });
    const receipt: Surface = {
      id: "report-5", place: "thread", live: false, question: false,
      messages: [
        { version: "v0.9", createSurface: { surfaceId: "report-5", catalogId: CATALOG_ID } },
        { version: "v0.9", updateComponents: { surfaceId: "report-5", components: [
          { id: "root", component: "Button", label: "Market", action: { event: { name: "knowledge-trace", context: { file: "0123456789abcdef0123456789abcdef" } } } },
        ] } },
      ] as unknown as Surface["messages"],
    };
    await act(async () => m.handlers().onMcp({ kind: "surfaces", list: [receipt] }));
    await act(async () => m.el.querySelector<HTMLButtonElement>('[data-surface-id="report-5"] button')?.click());
    expect(m.transport.sent).toContainEqual({ to: "main", kind: "open-knowledge", tab: "t-1", file: "0123456789abcdef0123456789abcdef" });
  });
});
