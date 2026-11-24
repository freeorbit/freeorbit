import { useVirtualizer, type VirtualItem } from "@tanstack/react-virtual";
import { useCallback, useLayoutEffect, useState, type RefObject } from "react";

/** What `scrollsDown` reads of a box. */
export interface BoxReading {
  overflowY: string;
  maxHeight: string;
  scrollHeight: number;
  clientHeight: number;
}

/**
 * Whether a box scrolls up and down: it scrolls, and something holds its
 * height, a cap or the layout around it, so its content can run past it. The
 * list's `own` box counts once it scrolls. A wide table's box, which scrolls
 * only sideways, reads as scrolling but has no cap and nothing past it, so
 * it is passed over (TEST-058).
 */
export function scrollsDown(box: BoxReading, own: boolean): boolean {
  if (box.overflowY !== "auto" && box.overflowY !== "scroll") return false;
  return own || box.maxHeight !== "none" || box.scrollHeight > box.clientHeight + 1;
}

function read(box: HTMLElement): BoxReading {
  const style = getComputedStyle(box);
  return { overflowY: style.overflowY, maxHeight: style.maxHeight, scrollHeight: box.scrollHeight, clientHeight: box.clientHeight };
}

/**
 * The box the rows scroll in: the list's own, when the page gave it a scroll;
 * else the nearest box around it that scrolls up and down; else the page's,
 * the shell's `main`. A wide table's box, which scrolls only sideways, is
 * passed over.
 */
function scrollBox(node: HTMLElement): HTMLElement | null {
  if (scrollsDown(read(node), true)) return node;
  for (let box = node.parentElement; box && box.tagName !== "MAIN"; box = box.parentElement) {
    if (scrollsDown(read(box), false)) return box;
  }
  return node.closest("main") ?? (document.scrollingElement as HTMLElement | null);
}

/** Up to this many rows, a list builds them all. */
export const ALL_BELOW = 200;

/** The rows in view of a long list, and the room the others would take above and below. */
export interface RowWindow {
  shown: VirtualItem[];
  /** The height of the rows scrolled away above, in pixels. */
  before: number;
  /** The height of the rows not reached below, in pixels. */
  after: number;
  /** Set as each shown row's ref, with its `data-index`, so its real height is used. */
  measure: (node: Element | null) => void;
  /** Scrolls the row at `index` into view, built or not, as a selected row needs. */
  reveal: (index: number) => void;
  /** The scroll box is found, so `reveal` can scroll it. */
  ready: boolean;
}

/**
 * Which rows of a long list to build: those in view of the nearest box that
 * scrolls, whether the list's own or the page's, and a few more each side.
 * `list` is the element the rows sit in. Rows are measured as they show, so
 * a row that wraps keeps its height (gap 46, D-DS-137, D-DS-138).
 *
 * Where the list sits in its box is read when the box or anything in it
 * changes size, or a part is added or taken away, not on every render
 * (PERF-073). The box is looked for again when the row count changes.
 */
export function useRowWindow(count: number, list: RefObject<HTMLElement | null>, estimate: number): RowWindow {
  const [box, setBox] = useState<HTMLElement | null>(null);
  const [margin, setMargin] = useState(0);

  useLayoutEffect(() => {
    const node = list.current;
    if (node) setBox(scrollBox(node));
  }, [list, count]);

  useLayoutEffect(() => {
    const node = list.current;
    if (!node || !box) return;
    const place = () => {
      const offset = box === node ? 0 : node.getBoundingClientRect().top - box.getBoundingClientRect().top + box.scrollTop;
      setMargin((old) => (Math.abs(offset - old) > 0.5 ? offset : old));
    };
    place();
    const sized = new ResizeObserver(place);
    const watch = () => {
      sized.disconnect();
      sized.observe(box);
      for (const part of box.children) sized.observe(part);
    };
    watch();
    const parts = new MutationObserver(() => {
      watch();
      place();
    });
    parts.observe(box, { childList: true });
    return () => {
      sized.disconnect();
      parts.disconnect();
    };
  }, [list, box]);

  const rows = useVirtualizer({
    count,
    getScrollElement: () => box,
    estimateSize: () => estimate,
    // A short list builds every row: windowing gains nothing there, and every
    // row stays reachable, for find on the page and a test's click.
    overscan: count <= ALL_BELOW ? count : 8,
    scrollMargin: margin,
  });
  const shown = rows.getVirtualItems();
  const first = shown[0];
  const last = shown[shown.length - 1];
  const reveal = useCallback((index: number) => rows.scrollToIndex(index, { align: "auto" }), [rows]);
  return {
    shown,
    before: first ? first.start - margin : 0,
    // With nothing shown yet, the whole list's room is below, so a box that
    // takes its content's height opens up and rows can show.
    after: last ? Math.max(0, rows.getTotalSize() - (last.end - margin)) : rows.getTotalSize(),
    measure: rows.measureElement,
    reveal,
    ready: box !== null,
  };
}
