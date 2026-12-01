// The data canvas: the deck's data graph drawn by React Flow, laid out by dagre. Read-only
// interactions (pan, zoom, fit, minimap, selection). The graph is read again 150 ms after the
// owner's data revision last changed; the layout is redone only when the graph's shape changes,
// and the viewport stays where the user left it (fit only on the first layout). The selected
// data are reported to the owner for the agent; "New derived data" adds one query reading them
// and opens its SQL editor. Sheets read and write numbers in the deck's language.

import { useEffect, useMemo, useRef, useState, useSyncExternalStore } from "react";
import { Controls, MiniMap, Panel, ReactFlow, type AriaLabelConfig } from "@xyflow/react";
import "@xyflow/react/dist/style.css";
import "./DataCanvas.css";
import { NumberLangContext } from "../a2ui/numberLang";
import { errorText } from "../api";
import type { DataGraph } from "../dataGraph";
import { Icon } from "../icons";
import { locale, onLocaleChange, t } from "../i18n";
import { Button } from "../primitives";
import type { DataCanvasCalls } from "./DataCanvasTab";
import { CanvasCalls, DataNode, type CanvasNodeCalls } from "./DataNode";
import { derivedSql } from "./derive";
import { selectChanges, toFlow } from "./flow";
import { dataId, layout, layoutKey } from "./layout";
import { OnSlide, SlideNode } from "./SlideNode";

/** How long the graph waits after the owner's last data revision before it is read again. */
const REFETCH_MS = 150;

const NODE_TYPES = { data: DataNode, slide: SlideNode };

/** The farthest zoom: below the nodes' collapse zoom, so a large deck fits in view. */
const MIN_ZOOM = 0.1;

/** How long a selection stays put before it is reported to the owner. */
const SELECT_MS = 300;

/**
 * The last selection report's number. The session ignores a number not above the last one of
 * this canvas, so it grows across remounts and windows: never below the clock.
 */
let lastSeq = 0;
function nextSeq(): number {
  lastSeq = Math.max(lastSeq + 1, Date.now());
  return lastSeq;
}

/** React Flow's labels and screen reader texts, in the interface language. */
function ariaLabels(): Partial<AriaLabelConfig> {
  return {
    // React Flow shows this one while keyboard access is on (its default), despite the name;
    // `default` shows only with keyboard access off, which this canvas never sets.
    "node.a11yDescription.keyboardDisabled": t("ui-data-canvas-aria-node"),
    "edge.a11yDescription.default": t("ui-data-canvas-aria-edge"),
    "controls.ariaLabel": t("ui-data-canvas-controls"),
    "controls.zoomIn.ariaLabel": t("ui-data-canvas-zoom-in"),
    "controls.zoomOut.ariaLabel": t("ui-data-canvas-zoom-out"),
    "controls.fitView.ariaLabel": t("ui-data-canvas-fit"),
    "minimap.ariaLabel": t("ui-data-canvas-minimap"),
  };
}

export function DataCanvas({ canvas, graph, revision, showSlide, api, canvasOpen, run, say }: DataCanvasCalls) {
  const [g, setG] = useState<DataGraph | null>(null);
  const read = useRef(graph);
  useEffect(() => {
    read.current = graph;
  }, [graph]);
  // Only the revision drives a read: a failed one is not retried until the revision moves.
  useEffect(() => {
    let live = true;
    const timer = setTimeout(() => {
      void read.current().then((next) => {
        if (live && next) setG(next);
      });
    }, REFETCH_MS);
    return () => {
      live = false;
      clearTimeout(timer);
    };
  }, [revision.graph]);

  // Laid out again only when the shape changes: `g` read through the key, never alone.
  const key = useMemo(() => (g ? layoutKey(g) : null), [g]);
  const pos = useMemo(() => (g ? layout(g) : null), [key]);
  const flow = useMemo(() => (g && pos ? toFlow(g, pos) : null), [g, pos]);

  const [selected, setSelected] = useState<ReadonlySet<string>>(new Set());
  const nodes = useMemo(() => flow?.nodes.map((n) => (selected.has(n.id) ? { ...n, selected: true } : n)) ?? [], [flow, selected]);
  const [selectedEdges, setSelectedEdges] = useState<ReadonlySet<string>>(new Set());
  const edges = useMemo(() => flow?.edges.map((e) => (selectedEdges.has(e.id) ? { ...e, selected: true } : e)) ?? [], [flow, selectedEdges]);
  const lang = useSyncExternalStore(onLocaleChange, locale);
  const labels = useMemo(ariaLabels, [lang]);

  // The selected data, in graph order (a data gone from the graph is no longer selected).
  const picked = useMemo(() => g?.data.filter((d) => selected.has(dataId(d.id))) ?? [], [g, selected]);
  const pickedKey = JSON.stringify(picked.map((d) => d.id));
  const owner = useRef({ api, canvas, say, canvasOpen });
  owner.current = { api, canvas, say, canvasOpen };
  // The last selection the owner took: a refused one is sent again on the next change.
  const reported = useRef("[]");
  useEffect(() => {
    if (pickedKey === reported.current) return;
    const timer = setTimeout(() => {
      const { api, canvas, say } = owner.current;
      void api.canvasSelect(canvas, nextSeq(), JSON.parse(pickedKey) as string[]).then(
        () => void (reported.current = pickedKey),
        (e) => say(errorText(e), true),
      );
    }, SELECT_MS);
    return () => clearTimeout(timer);
  }, [pickedKey]);
  // Another tab shown in its window: the agent no longer sees this canvas's selection. Closed
  // (alone or with its owner), nothing is left to clear: the host cleared it at the close, and
  // refuses a selection naming a closed canvas. Unmounted, the canvas has no toast left: a
  // refused clear goes to the console.
  useEffect(
    () => () => {
      const { api, canvas, canvasOpen } = owner.current;
      if (!canvasOpen()) return;
      void api
        .canvasSelect(canvas, nextSeq(), [])
        .catch((e) => console.error("data canvas selection not cleared", e));
    },
    [],
  );

  // A derive remembers the data there were. Once the owner took it, the graph it was taken with,
  // or else the next one, holds the new query: the first data it adds. Any later graph is not
  // looked at, so a data a peer or the agent adds then opens nothing.
  const [opening, setOpening] = useState<string | null>(null);
  const derived = useRef<{ before: ReadonlySet<string>; taken: boolean } | null>(null);
  const current = useRef(g);
  current.current = g;
  const look = (graph: DataGraph | null) => {
    const pending = derived.current;
    if (!pending?.taken || !graph) return false;
    const added = graph.data.find((d) => !pending.before.has(d.id));
    if (added) setOpening(added.id);
    return Boolean(added);
  };
  const derive = () => {
    if (!g || picked.length === 0) return;
    const pending = { before: new Set(g.data.map((d) => d.id)), taken: false };
    derived.current = pending;
    void run(api.dataAction({ action: "add-query", sql: derivedSql(picked.map((d) => d.name)) })).then((done) => {
      if (derived.current !== pending) return;
      if (!done) return void (derived.current = null);
      pending.taken = true;
      if (look(current.current)) derived.current = null;
    });
  };
  useEffect(() => {
    if (!derived.current?.taken) return;
    look(g);
    derived.current = null;
  }, [g]);
  const calls = useMemo<CanvasNodeCalls>(
    () => ({ api, run, say, showSlide, opening, opened: () => setOpening(null) }),
    [api, run, say, showSlide, opening],
  );

  if (!flow || !g) return <p className="empty">{t("ui-loading")}</p>;
  return (
    <NumberLangContext.Provider value={g.lang}>
      <CanvasCalls.Provider value={calls}>
        <OnSlide.Provider value={showSlide}>
          <ReactFlow
            className="data-canvas"
            aria-label={t("ui-data-canvas-graph")}
            nodes={nodes}
            edges={edges}
            nodeTypes={NODE_TYPES}
            onNodesChange={(c) => setSelected((s) => selectChanges(s, c))}
            onEdgesChange={(c) => setSelectedEdges((s) => selectChanges(s, c))}
            nodesDraggable={false}
            nodesConnectable={false}
            deleteKeyCode={null}
            elementsSelectable
            fitView
            minZoom={MIN_ZOOM}
            ariaLabelConfig={labels}
          >
            <MiniMap pannable zoomable />
            <Controls showInteractive={false} />
            <Panel position="top-left" className="data-canvas-toolbar">
              <Button className="data-canvas-derive" disabled={picked.length === 0} onClick={derive}>
                {Icon.add}
                {t("ui-data-canvas-derive")}
              </Button>
            </Panel>
          </ReactFlow>
        </OnSlide.Provider>
      </CanvasCalls.Provider>
    </NumberLangContext.Provider>
  );
}
