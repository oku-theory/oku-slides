// L'espace de travail de l'hôte : fenêtres, onglets, import d'un .pptx, glisser d'un onglet.

import type { Element, Messages, Op, SchemeSetting, Snapshot } from "./api";
import { host } from "./hostCall";
import type { KnowledgeRevision } from "./knowledge/types";
import type { PackKind } from "./packTypes";

/** What a tab edits. */
export type TabDocument =
  | { kind: "deck"; path: string | null; deck_uid: string | null }
  | { kind: "help"; locale: string }
  | { kind: "pack"; pack: string }
  | { kind: "theme"; theme: string }
  | { kind: "deck_pack"; deck_tab: string; pack: string }
  /** A deck's knowledge base: a view over deck tab `deck_tab`, with no session of its own. */
  | { kind: "knowledge"; deck_tab: string }
  /** A deck's data lineage: a view over deck tab `deck_tab`, opened right after it. */
  | { kind: "data_canvas"; deck_tab: string };

/** A tab, as the bar shows it. */
export interface TabInfo {
  id: string;
  title: string;
  dirty: boolean;
  /** Grows at each edit while unsaved; null while clean. Checked against the agent's close decision. */
  dirty_revision: number | null;
  /** A new deck never touched: opening a file replaces it. */
  pristine: boolean;
  /** Id of the deck's theme, or null. */
  theme: string | null;
  /** What the tab edits. */
  document: TabDocument;
  /** The pack or theme this tab created empty; collected when the tab leaves untouched. */
  created: string | null;
  /** The deck's knowledge revision; absent outside an awake deck tab. */
  knowledge?: KnowledgeRevision | null;
  /** The deck's data revision; absent where `knowledge` is. */
  data?: DataRevision | null;
}

/** What the data canvas compares to know it must re-read its graph. */
export interface DataRevision {
  /** A hash of the deck's data graph, as a decimal string (a u64). */
  graph: string;
  /** The tab shows its history: the canvas reads the deck set aside, read-only. */
  in_history: boolean;
}

/** What changes with deck tab `tab`'s theme or any edit of it: a data canvas reads its appearance again. */
export function ownerLook(tab: TabInfo | undefined): string {
  return JSON.stringify([tab?.theme ?? null, tab?.dirty ?? false, tab?.dirty_revision ?? null]);
}

/** A deck tab's file, or null for any other or unknown kind. */
export function tabPath(tab: TabInfo): string | null {
  const d = tab.document;
  switch (d.kind) {
    case "deck":
      return d.path;
    case "help":
    case "pack":
    case "theme":
    case "deck_pack":
    case "knowledge":
    case "data_canvas":
      return null;
    default: {
      // A kind this build does not know (a newer host): no file.
      const unknown: never = d;
      void unknown;
      return null;
    }
  }
}

/** The owner deck tab of a view of a deck tab (knowledge base, data canvas); null for any other document. */
export function viewOwner(doc: TabDocument | undefined): string | null {
  return doc?.kind === "knowledge" || doc?.kind === "data_canvas" ? doc.deck_tab : null;
}

/** The tab whose session serves `tab`: its owner deck tab for a view of a deck tab, else `tab` itself. */
export function sessionTab(view: WorkspaceView, tab: string): string {
  return viewOwner(view.windows.flatMap((w) => w.tabs).find((x) => x.id === tab)?.document) ?? tab;
}

/** The deck-pack tabs whose owner is deck tab `deckTab`, in every window. */
export function linkedTabs(windows: WindowView[], deckTab: string): TabInfo[] {
  return windows.flatMap((w) => w.tabs).filter((x) => x.document?.kind === "deck_pack" && x.document.deck_tab === deckTab);
}

/** The knowledge tab whose owner is deck tab `deckTab`, in any window; the host keeps one at most. */
export function knowledgeTabOf(windows: WindowView[], deckTab: string): TabInfo | undefined {
  return windows.flatMap((w) => w.tabs).find((x) => x.document?.kind === "knowledge" && x.document.deck_tab === deckTab);
}

/**
 * Would closing tab `tab` of window `win` empty the workspace? Then it stays.
 *
 * Never in Tauri (the host quits); in the browser, when the tab, its linkedTabs and its
 * views (knowledge, data canvas) are every tab of every window: a page cannot quit, so even a lone plain tab
 * stays. False for a tab the window does not hold.
 */
export function closeStays(view: WorkspaceView, win: string, tab: string, inTauri: boolean): boolean {
  if (inTauri || !view.windows.find((w) => w.label === win)?.tabs.some((x) => x.id === tab)) return false;
  const closing = new Set([tab, ...linkedTabs(view.windows, tab).map((x) => x.id)]);
  return view.windows.every((w) => w.tabs.every((x) => closing.has(x.id) || viewOwner(x.document) === tab));
}

/** What the opener is offered: a pack version, the switch to a copy, or a theme version. */
type OfferKind = { kind: "version" } | { kind: "copy"; from: string } | { kind: "theme" };

/** The deck a closed pack or theme tab may update, and what it would take. */
export type OpenerOffer = OfferKind & {
  /** The opener deck's tab. */
  tab: string;
  /** Its title, already a label: never escaped or re-labelled here. */
  title: string;
  /** Its deck identity. */
  deck_uid: string;
  /** The pack (or theme) the tab edited: the copy for a "copy" offer. */
  pack: string;
  /** That pack's name, already a label. */
  pack_name: string;
  /** The version it wrote. */
  version: string;
};

/** Une fenêtre : ses onglets et l'onglet actif. */
export interface WindowView {
  label: string;
  active: string;
  tabs: TabInfo[];
}

/** A .pptx given by the OS, for its window's import dialog, opened once per `id`. */
export interface ImportPick {
  window: string;
  path: string;
  /** Increasing number: a newer pick has a larger number. */
  id: number;
}

/** Les fenêtres et leurs onglets ; `focused` : la dernière fenêtre active. */
export interface WorkspaceView {
  /** Numéro croissant de la vue : une vue plus petite est plus ancienne. */
  generation: number;
  focused: string;
  /** L'agent est dans sa propre fenêtre. */
  agent_detached: boolean;
  /** The .pptx files given by the OS (argument, second instance, macOS), in order. */
  import_picks: ImportPick[];
  windows: WindowView[];
}

/**
 * La cible d'un import PowerPoint : retrofit sur des packs de layouts (ids, dans l'ordre ;
 * vide : `essentiel`) et un thème, ou hi-fi.
 */
export type ImportTarget = { mode: "retrofit"; layouts: string[]; theme: string | null } | { mode: "hifi" };

/** L'élément copié que l'hôte garde pour toutes les fenêtres, et la fenêtre qui l'a envoyé. */
export interface SharedClip {
  /** Onglet où il a été copié. */
  tab: string;
  /** Son texte au presse-papiers : encore là, c'est la dernière copie. */
  text: string;
  /** L'élément tel que la vue de sa slide le donnait. */
  element: Element;
  /** Label de la fenêtre qui l'a envoyé : elle ignore l'écho de sa diffusion. */
  origin: string;
}

/** Le dernier élément copié et son numéro, qui croît à chaque copie (0 sans copie). */
export interface ClipReply {
  clip: SharedClip | null;
  seq: number;
}

type WorkspaceRequest =
  | { cmd: "view" }
  | { cmd: "messages" }
  | { cmd: "set_locale"; locale: string | null }
  | { cmd: "scheme" }
  | { cmd: "set_scheme"; scheme: "light" | "dark" | null }
  | { cmd: "new_tab"; window: string }
  | { cmd: "open_tab"; window: string; path: string }
  | ({ cmd: "import_tab"; window: string; path: string; tune?: boolean } & ImportTarget)
  | { cmd: "open_help"; window: string; slide?: string }
  | { cmd: "same_deck"; path: string }
  | { cmd: "paste_element"; from: string; to: string; label: string; ops: Op[] }
  | { cmd: "clip" }
  | { cmd: "set_clip"; clip: SharedClip }
  | { cmd: "activate"; tab: string }
  | { cmd: "close"; tab: string; discard: boolean }
  | { cmd: "reorder"; tab: string; index: number }
  | { cmd: "move_tab"; tab: string; window: string | null; index: number | null }
  | { cmd: "new_window" }
  | { cmd: "close_window"; window: string; discard: string[] }
  | { cmd: "detach_agent" }
  | { cmd: "attach_agent" }
  | { cmd: "import_picked"; id: number }
  | { cmd: "dismiss_import_picks"; window: string; through: number }
  | { cmd: "open_pack"; tab: string; pack: string; widget: string | null }
  | { cmd: "open_theme"; tab: string; theme: string }
  | { cmd: "new_pack"; tab: string; kind: PackKind }
  | { cmd: "new_theme"; tab: string }
  | { cmd: "open_knowledge"; tab: string }
  | { cmd: "open_data_canvas"; tab: string }
  | { cmd: "focus_tab"; tab: string }
  | { cmd: "pack_opener"; tab: string };

const ws = <T>(req: WorkspaceRequest) => host<T>("workspace", { req }, "/api/workspace", req);

/** L'espace de travail : fenêtres et onglets. */
export const workspace = {
  view: () => ws<WorkspaceView>({ cmd: "view" }),
  messages: () => ws<Messages>({ cmd: "messages" }),
  /** Choisit la langue de l'interface (`null` : celle du système) ; ses messages. */
  setLocale: (locale: string | null) => ws<Messages>({ cmd: "set_locale", locale }),
  /** Schéma de l'interface choisi (`null` : celui du système). */
  scheme: () => ws<SchemeSetting>({ cmd: "scheme" }),
  /** Choisit le schéma de l'interface (`null` : celui du système). */
  setScheme: (scheme: "light" | "dark" | null) => ws<SchemeSetting>({ cmd: "set_scheme", scheme }),
  newTab: (window: string) => ws<WorkspaceView>({ cmd: "new_tab", window }),
  openTab: (window: string, path: string) => ws<WorkspaceView>({ cmd: "open_tab", window, path }),
  /** Importe un `.pptx` dans un nouvel onglet ; `tune` : l'agent le peaufine ensuite. Attend la fin de l'import. */
  importTab: (window: string, path: string, target: ImportTarget, tune: boolean) =>
    ws<WorkspaceView>({ cmd: "import_tab", window, path, tune, ...target }),
  /** L'aide de l'app, en lecture seule : son onglet s'il est ouvert, sinon un nouveau. */
  openHelp: (window: string) => ws<WorkspaceView>({ cmd: "open_help", window }),
  /** L'onglet qui tient déjà le deck de `path` sous un autre fichier. Ne change rien. */
  sameDeck: (path: string) => ws<{ tab: string | null; title: string | null }>({ cmd: "same_deck", path }),
  /** Applies `ops` pasting into `to` an element copied in `from`, with its assets and data. */
  pasteElement: (from: string, to: string, label: string, ops: Op[]) =>
    ws<Snapshot>({ cmd: "paste_element", from, to, label, ops }),
  /** Le dernier élément copié, dans n'importe quelle fenêtre. */
  clip: () => ws<ClipReply>({ cmd: "clip" }),
  /** Retient l'élément copié pour toutes les fenêtres (diffusé : `clip`). */
  setClip: (clip: SharedClip) => ws<ClipReply>({ cmd: "set_clip", clip }),
  activate: (tab: string) => ws<WorkspaceView>({ cmd: "activate", tab }),
  /** `discard` : l'utilisateur a choisi de perdre le travail non enregistré. */
  close: (tab: string, discard = false) => ws<WorkspaceView>({ cmd: "close", tab, discard }),
  reorder: (tab: string, index: number) => ws<WorkspaceView>({ cmd: "reorder", tab, index }),
  moveTab: (tab: string, window: string | null, index: number | null = null) =>
    ws<WorkspaceView>({ cmd: "move_tab", tab, window, index }),
  newWindow: () => ws<WorkspaceView>({ cmd: "new_window" }),
  closeWindow: (window: string, discard: string[]) => ws<WorkspaceView>({ cmd: "close_window", window, discard }),
  /** L'agent passe dans sa propre fenêtre. */
  detachAgent: () => ws<WorkspaceView>({ cmd: "detach_agent" }),
  /** L'agent revient dans la colonne de droite. */
  attachAgent: () => ws<WorkspaceView>({ cmd: "attach_agent" }),
  /** Le dialogue d'import du choix `id` est ouvert : l'hôte l'oublie (un choix plus récent reste). */
  importPicked: (id: number) => ws<WorkspaceView>({ cmd: "import_picked", id }),
  /** Forgets the picks of `window` up to id `through`, the user dismissing them; newer ones stay. */
  dismissImportPicks: (window: string, through: number) =>
    ws<WorkspaceView>({ cmd: "dismiss_import_picks", window, through }),
  /** Opens a pack from a tab, beside it or in place. */
  openPack: (tab: string, pack: string, widget: string | null) => ws<WorkspaceView>({ cmd: "open_pack", tab, pack, widget }),
  /** Opens theme `theme` in its own tab, after `tab`, or focuses the tab that has it. */
  openTheme: (tab: string, theme: string) => ws<WorkspaceView>({ cmd: "open_theme", tab, theme }),
  /** Creates an empty library pack of `kind` and opens it in its own tab, after `tab`. */
  newPack: (tab: string, kind: PackKind) => ws<WorkspaceView>({ cmd: "new_pack", tab, kind }),
  /** Creates an empty library theme and opens it in its own tab, after `tab`. */
  newTheme: (tab: string) => ws<WorkspaceView>({ cmd: "new_theme", tab }),
  /** Opens deck tab `tab`'s knowledge tab after it, or focuses the one it has. */
  openKnowledge: (tab: string) => ws<WorkspaceView>({ cmd: "open_knowledge", tab }),
  /** Opens deck tab `tab`'s data canvas after it, or activates the one it has. */
  openDataCanvas: (tab: string) => ws<WorkspaceView>({ cmd: "open_data_canvas", tab }),
  /** Activates `tab` in its window and focuses that window. */
  focusTab: (tab: string) => ws<WorkspaceView>({ cmd: "focus_tab", tab }),
  /** The deck a pack tab may update, if any. */
  packOpener: (tab: string) => ws<OpenerOffer | null>({ cmd: "pack_opener", tab }),
};

/**
 * Glisser un onglet hors de sa fenêtre (Tauri) : l'hôte lit le curseur lui-même.
 *
 * Jamais `screenX/screenY` : WKWebView ne les donne pas dans le repère des
 * fenêtres (écran au-dessus du principal). La fenêtre visée reçoit
 * `tab-drag` (fantôme, place de dépôt) puis `tab-drop`.
 */
export const tabDrag = {
  over: async (tab: string) => (await import("@tauri-apps/api/core")).invoke<void>("drag_tab_over", { tab }),
  leave: async () => (await import("@tauri-apps/api/core")).invoke<void>("drag_tab_leave"),
  drop: async (tab: string) => (await import("@tauri-apps/api/core")).invoke<WorkspaceView>("drop_tab", { tab }),
};

/** Onglet d'une autre fenêtre sous le pointeur, en coordonnées de cette page. */
export interface TabAt {
  tab: string;
  x: number;
  y: number;
}
