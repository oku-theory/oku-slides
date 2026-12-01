// How a read edge is drawn: solid for a current read, dashed and labeled with its version for a
// read at a tag or at the previous version, red into a failed query.

import type { DataNode, ReadEdge } from "../dataGraph";
import { t } from "../i18n";

export interface EdgeLook {
  dashed: boolean;
  /** The version read, as shown on the edge; `null` for the current one. */
  label: string | null;
  failed: boolean;
}

/** The look of read `e` into `target`, the data it feeds. */
export function edgeStyle(e: ReadEdge, target: DataNode): EdgeLook {
  const label = e.at === null ? null : e.at.kind === "tag" ? e.at.name : t("ui-data-canvas-previous");
  return { dashed: e.at !== null, label, failed: target.state === "failed" };
}
