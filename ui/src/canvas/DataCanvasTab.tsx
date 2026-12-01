// A data canvas tab: a second view of its owner deck tab, with no App. The owner's revision
// decides what shows: a loading line before the owner is read, a notice while the owner shows its
// history, else the canvas. The shell owns the canvas's toast and the calls it makes, and sends
// ⌘Z / ⇧⌘Z typed outside an editor to the owner's undo and redo.

import { useCallback, useEffect, useMemo, useRef, type ReactNode } from "react";
import { errorText, tabApi, type DataRevision, type Snapshot, type TabApi, type WorkspaceView } from "../api";
import { linkTransport } from "../agent/link";
import type { DataGraph } from "../dataGraph";
import { t } from "../i18n";
import { useToast } from "../useToast";
import { canvasKey } from "./canvasKeys";
import { revealSlide } from "./revealSlide";
import "./DataCanvasTab.css";

/** What the canvas inside the shell calls. */
export interface DataCanvasCalls {
  /** This canvas tab's id, which names its selection to the owner. */
  canvas: string;
  revision: DataRevision;
  /** The owner's data graph; `null`, with an error toast, when it could not be read. */
  graph: () => Promise<DataGraph | null>;
  /** Shows slide `slide` in the owner deck tab, in whichever window holds it. */
  showSlide: (slide: string) => void;
  /** The owner deck tab's calls. */
  api: TabApi;
  /** Whether this canvas tab is still open, read at the time of the call. */
  canvasOpen: () => boolean;
  /** Waits for an owner call; `null`, with an error toast, when it failed. */
  run: (p: Promise<Snapshot>) => Promise<Snapshot | null>;
  say: (m: string, error?: boolean) => void;
}

export interface DataCanvasTabProps {
  /** This canvas tab. */
  tab: string;
  owner: string;
  /** The owner's data revision; `undefined` until the owner is read. */
  revision: DataRevision | undefined;
  /** Whether this canvas tab is still open, read at the time of the call. */
  canvasOpen: () => boolean;
  children: (calls: DataCanvasCalls) => ReactNode;
}

export function DataCanvasTab({ tab, owner, revision, canvasOpen, children }: DataCanvasTabProps) {
  const toast = useToast();
  const { say } = toast;
  const api = useMemo(() => tabApi(owner), [owner]);
  const inHistory = useRef(revision?.in_history ?? false);
  inHistory.current = revision?.in_history ?? false;

  const graph = useCallback(async () => {
    try {
      const g = await api.dataGraph();
      // The host gives no graph only in history, where the notice shows instead: a bug otherwise.
      if (g === null && !inHistory.current) say(t("ui-data-canvas-graph-failed"), true);
      return g;
    } catch (e) {
      say(errorText(e), true);
      return null;
    }
  }, [api, say]);

  const showSlide = useCallback(
    (slide: string) => {
      const run = (p: Promise<WorkspaceView>) =>
        p.catch((e) => {
          say(errorText(e), true);
          return null;
        });
      void revealSlide(owner, slide, run, linkTransport()).catch((e) => say(errorText(e), true));
    },
    [owner, say],
  );

  const run = useCallback(
    (p: Promise<Snapshot>) =>
      p.catch((e) => {
        say(errorText(e), true);
        return null;
      }),
    [say],
  );

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      const step = canvasKey(e);
      if (!step) return;
      e.preventDefault();
      void run(step === "undo" ? api.undo() : api.redo());
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [api, run]);

  return (
    <div className="data-canvas-tab">
      {revision === undefined ? (
        <p className="empty">{t("ui-loading")}</p>
      ) : revision.in_history ? (
        <p className="empty" role="status">{t("ui-data-canvas-in-history")}</p>
      ) : (
        children({ canvas: tab, revision, graph, showSlide, api, canvasOpen, run, say })
      )}
      {toast.node}
    </div>
  );
}
