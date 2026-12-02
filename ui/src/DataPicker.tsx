// "Which data?": inserting a table, or a chart whose seed has its view, in a deck that has data
// asks what it shows. "New
// data" keeps the grid's seed, whose pack example data the session copies; a data of the deck
// binds the seed to it (`boundSeed`), in the same single add.

import { useEffect, useRef, useState } from "react";
import type { KeyboardEvent, ReactElement } from "react";
import { errorText, type TabApi } from "./api";
import { bindsData, boundSeed, unbindableSeed } from "./boundSeed";
import type { DataNode } from "./dataGraph";
import { t } from "./i18n";
import { useModalFrame } from "./modalFrame";
import type { AddWidget } from "./packTypes";
import { Button, IconButton } from "./primitives";

interface Props {
  /** The deck's data, in the `data_graph` read's order. */
  nodes: readonly DataNode[];
  /** `null`: new data (the example copy); else the id of the data picked. */
  onPick: (data: string | null) => void;
  onCancel: () => void;
}

/**
 * The modal list: "New data" first, then each data by name (text only), its kind and size, a
 * failed query marked. ↑ ↓ move, Enter picks, Escape cancels (`useModalFrame`).
 */
export function DataPicker({ nodes, onPick, onCancel }: Props) {
  const ref = useRef<HTMLDivElement>(null);
  const first = useRef<HTMLButtonElement>(null);
  const { onClickCapture, armed } = useModalFrame(ref, { onEscape: onCancel });
  // "New data" takes the focus (the frame had put it on the dialog).
  useEffect(() => first.current?.focus(), []);
  const rows = () => [...(ref.current?.querySelectorAll<HTMLButtonElement>("button.data-pick") ?? [])];

  // Keys stay in the dialog: none reaches the app's shortcuts.
  const onKeyDown = (e: KeyboardEvent<HTMLDivElement>) => {
    e.stopPropagation();
    if (e.nativeEvent.isComposing) return;
    const list = rows();
    const at = list.findIndex((b) => b === document.activeElement);
    if (e.key === "Enter") {
      // A row through a click, so the opening guard (`onClickCapture`) applies to Enter too;
      // the close button keeps its own Enter.
      if (at < 0) return;
      list[at].click();
      e.preventDefault();
      return;
    }
    const step = e.key === "ArrowDown" ? 1 : e.key === "ArrowUp" ? -1 : 0;
    if (step === 0) return;
    const next = list[Math.min(list.length - 1, Math.max(0, at + step))];
    next?.focus();
    next?.scrollIntoView?.({ block: "nearest" });
    e.preventDefault();
  };

  return (
    <div className="picker-scrim" onPointerDown={onCancel}>
      <div
        ref={ref}
        className="picker data-picker"
        role="dialog"
        aria-modal="true"
        aria-labelledby="data-picker-title"
        tabIndex={-1}
        data-armed={armed || undefined}
        onClickCapture={onClickCapture}
        onPointerDown={(e) => e.stopPropagation()}
        onKeyDown={onKeyDown}
      >
        <div className="picker-head">
          <h2 id="data-picker-title">{t("ui-data-picker-title")}</h2>
          <span className="caption">{t("ui-data-picker-keys")}</span>
          <IconButton
            className="object token"
            label={t("ui-picker-close")}
            onClick={onCancel}
            icon={<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.5" strokeLinecap="round"><path d="M6 6l12 12M18 6L6 18" /></svg>}
          />
        </div>
        <div className="data-picks" role="group" aria-label={t("ui-data-picker-list")}>
          <Button ghost className="data-pick" ref={first} onClick={() => onPick(null)}>
            {t("ui-data-picker-new")}
          </Button>
          {nodes.map((n) => (
            <Button key={n.id} ghost className="data-pick" onClick={() => onPick(n.id)}>
              <span className="data-pick-name">{n.name}</span>
              <span className="data-pick-meta">
                {t(n.kind === "query" ? "ui-data-kind-query" : "ui-data-kind-manual")}
                {" · "}
                {t("ui-data-size", { columns: n.columns, rows: n.rows })}
              </span>
              {n.state === "failed" && <span className="data-pick-state is-failed">{t("ui-data-state-failed")}</span>}
            </Button>
          ))}
        </div>
      </div>
    </div>
  );
}

/** What the insert flow needs of the tab. */
interface DataPickContext {
  api: Pick<TabApi, "dataGraph">;
  /** Inserts `widget` from its seed on the slide shown (`useSlideOps.addElement`). */
  add: (widget: AddWidget) => void;
  /** Tells the user something went wrong. */
  say: (message: string, error: true) => void;
}

/** What the insert flow gives the tab. */
interface DataPick {
  /** Inserts `widget`, asking which data first when `bindsData` holds in a deck with data. */
  insert: (widget: AddWidget) => void;
  /** The picker, to render while asking; `null` otherwise. */
  picker: ReactElement | null;
  /** Reading the deck's data or asking: a dialog is up, nothing behind it reacts. */
  busy: boolean;
}

/**
 * The user's insert of a grid widget: a table or a chart in a deck with data first asks which
 * data (`picker`); any other insert goes straight to `add`, a chart seeded without its view
 * with a word on updating Base. An insert while the deck's data are
 * read or asked about is ignored.
 */
export function useDataPick({ api, add, say }: DataPickContext): DataPick {
  const [asking, setAsking] = useState<{ widget: AddWidget; nodes: readonly DataNode[] } | null>(null);
  const [reading, setReading] = useState(false);
  // Synchronous guard: a second insert in the same render sees the first one.
  const busy = useRef(false);
  // The read answers later: it adds and speaks through this render's callbacks, not the caller's.
  const latest = useRef({ add, say });
  latest.current = { add, say };
  const done = () => {
    busy.current = false;
    setReading(false);
  };
  const insert = (widget: AddWidget) => {
    if (busy.current) return;
    if (!bindsData(widget.name, widget.seed.params)) {
      add(widget);
      if (unbindableSeed(widget.name, widget.seed.params)) say(t("ui-data-picker-old-chart"), true);
      return;
    }
    busy.current = true;
    setReading(true);
    api.dataGraph().then(
      (graph) => {
        if (graph !== null && graph.data.length > 0) {
          // Still busy, now asking.
          setReading(false);
          setAsking({ widget, nodes: graph.data });
          return;
        }
        done();
        // `null` only while the tab shows its history, where nothing is inserted.
        if (graph === null) latest.current.say(t("ui-data-picker-failed"), true);
        else latest.current.add(widget);
      },
      (e) => {
        done();
        latest.current.say(errorText(e), true);
      },
    );
  };
  const close = () => {
    setAsking(null);
    done();
  };
  const pick = (data: string | null) => {
    if (!asking) return;
    close();
    const { widget } = asking;
    const params = data === null ? null : boundSeed(widget.name, widget.seed.params, data);
    add(params === null ? widget : { ...widget, seed: { ...widget.seed, params } });
  };
  const picker = asking ? <DataPicker nodes={asking.nodes} onPick={pick} onCancel={close} /> : null;
  return { insert, picker, busy: reading || asking !== null };
}
