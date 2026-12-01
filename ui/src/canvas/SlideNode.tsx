// A slide in the data canvas: its number and title, in the last column; a click shows the slide
// in its deck tab. Titles are untrusted text and render as text.

import { createContext, useContext } from "react";
import { Handle, Position, type NodeProps } from "@xyflow/react";
import { t } from "../i18n";
import type { SlideFlowNode } from "./flow";

/** What a slide node calls when clicked: shows slide `slide` in the owner deck tab. */
export const OnSlide = createContext<((slide: string) => void) | null>(null);

export function SlideNode({ data: { slide } }: NodeProps<SlideFlowNode>) {
  const onSlide = useContext(OnSlide);
  if (!onSlide) throw new Error("SlideNode outside a data canvas");
  return (
    <>
      <Handle type="target" position={Position.Left} isConnectable={false} />
      <button type="button" className="slide-node" onClick={() => onSlide(slide.slide)}>
        <span className="slide-node-number">{t("ui-slide-alt", { n: slide.number })}</span>
        {slide.title !== null && <span className="slide-node-title">{slide.title}</span>}
      </button>
    </>
  );
}
