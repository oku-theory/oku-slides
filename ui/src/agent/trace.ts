// The receipt's traces: the element or knowledge file a click shows.

import type { QuickAction } from "./quick";

/** The action name of a receipt's trace button (Rust `TRACE_EVENT`). */
export const TRACE_EVENT = "trace";

/** The element a trace names, and whether its click opens the data pane. */
export interface TraceTarget {
  slide: string;
  element: string;
  pane: boolean;
}

const id = (v: unknown): v is string => typeof v === "string" && v !== "";

/** The target of a `trace` action, or `null` for any other action or a malformed context. */
export function traceTarget(a: QuickAction): TraceTarget | null {
  if (a.name !== TRACE_EVENT) return null;
  const { slide, element, pane } = a.context;
  if (!id(slide) || !id(element) || typeof pane !== "boolean") return null;
  return { slide, element, pane };
}

/** The action name of a receipt's knowledge file chip (Rust `KNOWLEDGE_TRACE_EVENT`). */
export const KNOWLEDGE_TRACE_EVENT = "knowledge-trace";

/** A knowledge file id: 32 lowercase hex digits (core's checked file id). */
export const KNOWLEDGE_FILE_ID = /^[0-9a-f]{32}$/;

/** The file a `knowledge-trace` action names, or `null` for any other action or a malformed id. */
export function knowledgeTraceFile(a: QuickAction): string | null {
  if (a.name !== KNOWLEDGE_TRACE_EVENT) return null;
  const { file } = a.context;
  return typeof file === "string" && KNOWLEDGE_FILE_ID.test(file) ? file : null;
}
