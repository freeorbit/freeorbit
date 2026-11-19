import type { CSSProperties, ReactNode } from "react";

import { PaneHandle, usePaneWidth, widthVar } from "../PaneHandle/PaneHandle.tsx";
import { LIST_LIMITS } from "../PaneHandle/paneWidth.ts";
import styles from "./SplitPanes.module.css";

/** Which kept width a split uses, and what its handle is called aloud. */
export interface SplitPane {
  /** Unique per screen, such as `uplink.checklist` (D-DS-043). */
  id: string;
  /** Such as "Resize the service list". */
  label: string;
}

/** The first pane's width and the room both share, from the split's own children. */
function measure(node: HTMLElement) {
  const first = node.firstElementChild as HTMLElement | null;
  const handle = first?.nextElementSibling as HTMLElement | null;
  return { size: first?.offsetWidth ?? 0, room: node.clientWidth - (handle?.offsetWidth ?? 0) };
}

/**
 * Two panes side by side with a pane handle between them (D-DS-041, D-DS-042).
 * `start` and `end` are each one element, laid out as the split's columns.
 * The start pane is `--split-start` wide, 340px unless the page sets it, until
 * one is dragged. Below the breakpoint the panes stack.
 */
export function SplitPanes({
  pane,
  start,
  end,
  className,
  style,
}: {
  pane: SplitPane;
  start: ReactNode;
  end: ReactNode;
  className?: string;
  style?: CSSProperties;
}) {
  const { width, observe, handle } = usePaneWidth(pane.id, pane.label, LIST_LIMITS, "end", measure);
  return (
    <div
      ref={observe}
      className={className ? `${styles.split} ${className}` : styles.split}
      style={{ ...style, ...widthVar("--split-start", width) }}
    >
      {start}
      <PaneHandle {...handle} />
      {end}
    </div>
  );
}
