import { useVirtualizer, type VirtualItem } from "@tanstack/react-virtual";
import { useLayoutEffect, useRef, useState, type CSSProperties, type Key, type ReactNode, type RefObject } from "react";

import { rowsClass } from "../Box/Box.tsx";
import styles from "./WindowedRows.module.css";

/** Whether a box scrolls up and down: it scrolls, and something caps its height. */
function scrollsDown(box: HTMLElement, own: boolean): boolean {
  const style = getComputedStyle(box);
  if (style.overflowY !== "auto" && style.overflowY !== "scroll") return false;
  return own || style.maxHeight !== "none";
}

/**
 * The box the rows scroll in: the list's own, when the page gave it a scroll;
 * else the nearest box around it with a capped height and a scroll; else the
 * page's, the shell's `main`. A wide table's box, which scrolls only
 * sideways and has no cap, is passed over.
 */
function scrollBox(node: HTMLElement): HTMLElement | null {
  if (scrollsDown(node, true)) return node;
  for (let box = node.parentElement; box && box.tagName !== "MAIN"; box = box.parentElement) {
    if (scrollsDown(box, false)) return box;
  }
  return node.closest("main") ?? (document.scrollingElement as HTMLElement | null);
}

/** The rows in view of a long list, and the room the others would take above and below. */
export interface RowWindow {
  shown: VirtualItem[];
  /** The height of the rows scrolled away above, in pixels. */
  before: number;
  /** The height of the rows not reached below, in pixels. */
  after: number;
  /** Set as each shown row's ref, with its `data-index`, so its real height is used. */
  measure: (node: Element | null) => void;
}

/**
 * Which rows of a long list to build: those in view of the nearest box that
 * scrolls, whether the list's own or the page's, and a few more each side.
 * `list` is the element the rows sit in. Rows are measured as they show, so
 * a row that wraps keeps its height (gap 46, D-DS-137, D-DS-138).
 */
export function useRowWindow(count: number, list: RefObject<HTMLElement | null>, estimate: number): RowWindow {
  const [box, setBox] = useState<HTMLElement | null>(null);
  const [margin, setMargin] = useState(0);
  // What sits above the list in its scroll box can change, so this is read after every render.
  useLayoutEffect(() => {
    const node = list.current;
    if (!node) return;
    const found = scrollBox(node);
    if (found !== box) setBox(found);
    const offset = !found || found === node ? 0 : node.getBoundingClientRect().top - found.getBoundingClientRect().top + found.scrollTop;
    if (Math.abs(offset - margin) > 0.5) setMargin(offset);
  });
  const rows = useVirtualizer({
    count,
    getScrollElement: () => box,
    estimateSize: () => estimate,
    overscan: 8,
    scrollMargin: margin,
  });
  const shown = rows.getVirtualItems();
  const first = shown[0];
  const last = shown[shown.length - 1];
  return {
    shown,
    before: first ? first.start - margin : 0,
    // With nothing shown yet, the whole list's room is below, so a box that
    // takes its content's height opens up and rows can show.
    after: last ? Math.max(0, rows.getTotalSize() - (last.end - margin)) : rows.getTotalSize(),
    measure: rows.measureElement,
  };
}

/**
 * `Rows` for a list that can pass 500 rows (D-DS-138): the same frame and
 * lines, but only the rows in view are built, so a long list costs what is on
 * screen. The page gives it a height, as it would `Rows`. `empty` shows in the
 * frame when there are no items. `style` is for a sample's own height.
 */
export function WindowedRows<T>({
  items,
  rowKey,
  renderRow,
  estimate,
  plain,
  className,
  style,
  empty,
}: {
  items: T[];
  rowKey: (item: T) => Key;
  renderRow: (item: T) => ReactNode;
  /** About how tall one row is, in pixels, until it is measured. */
  estimate: number;
  plain?: boolean;
  className?: string;
  style?: CSSProperties;
  empty?: ReactNode;
}) {
  const list = useRef<HTMLDivElement>(null);
  const slots = useRowWindow(items.length, list, estimate);
  return (
    <div ref={list} className={[rowsClass(plain), styles.windowed, className].filter(Boolean).join(" ")} style={style}>
      {items.length === 0 && empty}
      {slots.before > 0 && <div aria-hidden="true" style={{ height: slots.before }} />}
      {slots.shown.map((slot) => {
        const item = items[slot.index];
        return item === undefined ? null : (
          <div key={rowKey(item)} data-index={slot.index} ref={slots.measure}>
            {renderRow(item)}
          </div>
        );
      })}
      {slots.after > 0 && <div aria-hidden="true" style={{ height: slots.after }} />}
    </div>
  );
}
