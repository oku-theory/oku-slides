// A data node of the canvas: its header (kind, name, state, size, column names, a query's error)
// and, on screen from the collapse zoom on or expanded, the owner's `data-sheet` surface of it,
// read again only when the data's version, its views or the page move. A sheet gesture goes where the data pane sends it:
// an edit to the owner session, another page to this node, another data to its node, a view to
// its slide. Names are untrusted text, rendered as text.

import { createContext, lazy, Suspense, useContext, useEffect, useRef, useState } from "react";
import { Handle, Position, useReactFlow, useStore, type NodeProps, type ReactFlowState } from "@xyflow/react";
import type { Snapshot, TabApi } from "../api";
import { type DataRoute, isPanelAction, routeDataAction } from "../dataActions";
import { STATE_LABEL } from "../DataList";
import { t } from "../i18n";
import { Icon } from "../icons";
import { IconToggle } from "../primitives";
import { useDataSheetSurface } from "../useDataSheetSurface";
import type { DataFlowNode } from "./flow";
import { dataId, NODE_BOX } from "./layout";
import { COLLAPSE_ZOOM, nodeMode } from "./nodeMode";

// The sheet's surface, loaded with the agent thread's chunk.
const HostSettings = lazy(() => import("../HostSettings"));

/** What the canvas's data nodes call: the owner's api, and the data whose SQL editor to open. */
export interface CanvasNodeCalls {
  api: TabApi;
  run: (p: Promise<Snapshot>) => Promise<Snapshot | null>;
  say: (m: string, error?: boolean) => void;
  /** Shows slide `slide` in the owner deck tab. */
  showSlide: (slide: string) => void;
  /** The data just derived, whose node opens and focuses its SQL editor; then `opened()`. */
  opening: string | null;
  opened: () => void;
}

export const CanvasCalls = createContext<CanvasNodeCalls | null>(null);

const KIND = {
  manual: { label: "ui-data-kind-manual", icon: Icon.table },
  query: { label: "ui-data-kind-query", icon: Icon.code },
} as const;

/** Whether node `id`'s box overlaps the viewport. */
function onScreen(s: ReactFlowState, id: string): boolean {
  const p = s.nodeLookup.get(id)?.internals.positionAbsolute;
  if (!p) return false;
  const [x, y, k] = s.transform;
  const left = p.x * k + x;
  const top = p.y * k + y;
  return left < s.width && top < s.height && left + NODE_BOX.data.w * k > 0 && top + NODE_BOX.data.h * k > 0;
}

/** Where the SQL editor of a sheet is. */
const SQL_FIELD = ".data-query-sql";

export function DataNode({ id, data: { node } }: NodeProps<DataFlowNode>) {
  const calls = useContext(CanvasCalls);
  if (!calls) throw new Error("DataNode outside a data canvas");
  const { api, run, say, showSlide, opening, opened } = calls;
  const { fitView } = useReactFlow();
  const [expanded, setExpanded] = useState(false);
  const [everShown, setEverShown] = useState(false);
  const [offset, setOffset] = useState(0);
  // A string: the node draws again only when its mode changes, not on every pan.
  const mode = useStore((s) => nodeMode(s.transform[2], onScreen(s, id), expanded, everShown));
  // Below the collapse zoom a node forgets it was shown: zooming back in fetches only what shows.
  const far = useStore((s) => s.transform[2] < COLLAPSE_ZOOM);
  useEffect(() => {
    if (mode === "sheet") setEverShown(true);
    else if (far) setEverShown(false);
  }, [mode, far]);

  const take = (route: DataRoute): Promise<Snapshot> | null => {
    if (route.to === "session") return api.dataAction(route.action);
    if (route.to === "element") showSlide(route.slide);
    else if (route.data === node.id) setOffset(route.offset);
    else void fitView({ nodes: [{ id: dataId(route.data) }], duration: 200 });
    return null;
  };
  const sheet = useDataSheetSurface({
    api,
    data: node.id,
    offset,
    active: mode === "sheet",
    // The sheet names the views showing the data, which its version does not cover.
    key: `${node.version}|${JSON.stringify(node.users)}`,
    send: (_, { name, context }) => (name === "data" && isPanelAction(context.edit) ? take(routeDataAction(context.edit)) : null),
    run,
    say,
  });

  // A derived data opens its sheet, comes into view and gives its SQL editor the focus once drawn.
  const body = useRef<HTMLDivElement>(null);
  const isOpening = opening === node.id;
  useEffect(() => {
    if (!isOpening) return;
    setExpanded(true);
    const el = body.current;
    if (!el) return;
    const focus = () => {
      const sql = el.querySelector<HTMLElement>(SQL_FIELD);
      if (!sql) return false;
      // The viewport brings the drawn node into view; the browser must not scroll the canvas's box.
      void fitView({ nodes: [{ id }], maxZoom: 1, duration: 200 });
      sql.focus({ preventScroll: true });
      opened();
      return true;
    };
    if (focus()) return;
    const watch = new MutationObserver(() => focus() && watch.disconnect());
    watch.observe(el, { childList: true, subtree: true });
    return () => watch.disconnect();
  }, [isOpening]);

  const kind = KIND[node.kind];
  return (
    <>
      <Handle type="target" position={Position.Left} isConnectable={false} />
      <div className={`data-node is-${mode}`} ref={body}>
        <header className="data-node-header">
          <span className="data-node-kind" role="img" aria-label={t(kind.label)} title={t(kind.label)}>{kind.icon}</span>
          <span className="data-node-name">{node.name}</span>
          {node.state && <span className={`data-node-state is-${node.state}`}>{t(STATE_LABEL[node.state])}</span>}
          <IconToggle
            className="data-node-expand nodrag"
            label={t("ui-data-canvas-expand")}
            pressed={expanded}
            onToggle={() => setExpanded((e) => !e)}
            icon={Icon.paneMaximize}
          />
        </header>
        {mode === "sheet" && sheet.surface ? (
          <div className="data-node-sheet nodrag nowheel nopan">
            <Suspense fallback={null}>
              <HostSettings surface={sheet.surface} outcome={sheet.outcome} onAction={(s, a) => void sheet.onAction(s, a)} onError={(m) => say(m, true)} />
            </Suspense>
          </div>
        ) : (
          <>
            <p className="data-node-meta" title={t("ui-data-size", { columns: node.columns, rows: node.rows })}>
              {t("ui-data-canvas-size", { rows: node.rows, columns: node.columns })}
            </p>
            {node.column_names.length > 0 && (
              <ul className="data-node-columns" aria-label={t("ui-data-canvas-columns")}>
                {node.column_names.map((name, i) => <li key={i}>{name}</li>)}
              </ul>
            )}
            {node.query_error !== null && <p className="data-node-error">{node.query_error}</p>}
          </>
        )}
      </div>
      <Handle type="source" position={Position.Right} isConnectable={false} />
    </>
  );
}
