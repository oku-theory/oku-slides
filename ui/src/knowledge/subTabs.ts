// Each knowledge tab's open files and shown file, kept outside its view: a tab switch unmounts
// the view, and coming back shows the same sub-tabs. The workspace drops the entries of closed tabs.
// A file requested for a tab (a receipt's knowledge chip) waits here until the tab's view takes
// it: it may not be mounted yet, or not have read its tree.

import { useEffect, useRef } from "react";
import type { KnowledgeNode } from "./types";

/** A knowledge tab's sub-tabs: its open files, as the last tree has them, and the shown one. */
export interface SubTabs {
  open: KnowledgeNode[];
  active: string | null;
}

const kept = new Map<string, SubTabs>();
/** The file last requested per tab, until taken. */
const requested = new Map<string, string>();
/** The mounted views' request listeners, per tab. */
const listeners = new Map<string, Set<() => void>>();

/** The sub-tabs knowledge tab `tab` last showed; `undefined` before its first read. */
export function subTabsOf(tab: string): SubTabs | undefined {
  return kept.get(tab);
}

/** Keeps knowledge tab `tab`'s sub-tabs. */
export function keepSubTabs(tab: string, subTabs: SubTabs): void {
  kept.set(tab, subTabs);
}

/** Drops the sub-tabs and request of every tab not in `live`. */
export function pruneSubTabs(live: ReadonlySet<string>): void {
  for (const tab of kept.keys()) if (!live.has(tab)) kept.delete(tab);
  for (const tab of requested.keys()) if (!live.has(tab)) requested.delete(tab);
}

/** Asks knowledge tab `tab` to show file `file`; a newer request replaces one not yet taken. */
export function requestFile(tab: string, file: string): void {
  requested.set(tab, file);
  for (const cb of [...(listeners.get(tab) ?? [])]) cb();
}

/**
 * Offers tab `tab`'s requested file to `onFile` on mount and at each request; `onFile` returns
 * whether it took it (a view that has not read its tree yet leaves it). The returned function
 * offers it again, once the tree is read.
 */
export function useRequestedFile(tab: string, onFile: (file: string) => boolean): () => void {
  const latest = useRef(onFile);
  latest.current = onFile;
  const offer = useRef(() => {});
  offer.current = () => {
    const file = requested.get(tab);
    if (file !== undefined && latest.current(file)) requested.delete(tab);
  };
  useEffect(() => {
    const cb = () => offer.current();
    let set = listeners.get(tab);
    if (!set) listeners.set(tab, (set = new Set()));
    set.add(cb);
    cb();
    return () => {
      set.delete(cb);
      if (set.size === 0) listeners.delete(tab);
    };
  }, [tab]);
  return useRef(() => offer.current()).current;
}
