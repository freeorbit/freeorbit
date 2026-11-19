import { type CSSProperties, type KeyboardEvent, type PointerEvent, useCallback, useRef, useState } from "react";

import { fitWidth, keyWidth, type PaneLimits, readWidth, widest, windowStore, writeWidth } from "./paneWidth.ts";
import styles from "./PaneHandle.module.css";

/** What a pane's element and the room beside it measure now. */
export interface PaneSize {
  /** The pane's own width. */
  size: number;
  /** The width the pane and the panel beside it share. */
  room: number;
}

/** A resizable pane's width, kept per screen (D-DS-043). */
export interface PaneWidth {
  /** The width to draw, or null for the page's default. */
  width: number | null;
  /** The ref for the element whose resizes `measure` reads. */
  observe: (node: HTMLElement | null) => void;
  handle: PaneHandleProps;
}

/**
 * The kept width of the pane `id` (such as `uplink.checklist`), with the props
 * for its handle. `measure` reads the pane's width and the room from the
 * observed element, each time it resizes.
 */
export function usePaneWidth(
  id: string,
  label: string,
  limits: PaneLimits,
  edge: "start" | "end",
  measure: (node: HTMLElement) => PaneSize,
): PaneWidth {
  const [kept, setKept] = useState<number | null>(() => readWidth(windowStore(), id));
  const [seen, setSeen] = useState<PaneSize>({ size: 0, room: 0 });
  const cleanup = useRef<(() => void) | null>(null);
  const measured = useRef(measure);
  measured.current = measure;

  const observe = useCallback((node: HTMLElement | null) => {
    cleanup.current?.();
    cleanup.current = null;
    if (!node) return;
    const read = () => {
      const next = measured.current(node);
      setSeen((last) => (last.size === next.size && last.room === next.room ? last : next));
    };
    read();
    const resized = new ResizeObserver(read);
    resized.observe(node);
    cleanup.current = () => resized.disconnect();
  }, []);

  // Kept in step with the drawn width, so the write at a drag's end needs no render.
  const latest = useRef(kept);
  const resize = useCallback(
    (width: number) => {
      const next = fitWidth(width, limits, seen.room);
      latest.current = next;
      // The same width again is skipped by React, so a still pointer redraws nothing.
      setKept(next);
    },
    [limits, seen.room],
  );
  // Storage is written once a drag or key ends, not on every move (PERF-034).
  const save = useCallback(() => writeWidth(windowStore(), id, latest.current), [id]);
  const reset = useCallback(() => {
    latest.current = null;
    setKept(null);
    writeWidth(windowStore(), id, null);
  }, [id]);

  // Before the first measure there is no room to fit to, so the kept width is drawn as it is.
  const width = kept == null ? null : seen.room > 0 ? fitWidth(kept, limits, seen.room) : kept;
  return {
    width,
    observe,
    handle: { label, edge, limits, size: width ?? seen.size, room: seen.room, onResize: resize, onDone: save, onReset: reset },
  };
}

export interface PaneHandleProps {
  /** Read aloud, such as "Resize the service list". */
  label: string;
  /** `end` sits on the pane's right edge, `start` on its left. */
  edge: "start" | "end";
  limits: PaneLimits;
  size: number;
  room: number;
  /** Called during a drag or on a key, with the width asked for. */
  onResize: (width: number) => void;
  /** Called once a drag ends or a key has moved it, to keep the width. */
  onDone: () => void;
  onReset: () => void;
  className?: string;
}

/**
 * The edge between two panels you can widen (D-DS-042): drag it, use the
 * arrow keys, Home, and End, or reset it with Enter or a double-click. It
 * draws nothing at rest, and is hidden below the breakpoint.
 */
export function PaneHandle({ label, edge, limits, size, room, onResize, onDone, onReset, className }: PaneHandleProps) {
  const drag = useRef<{ x: number; size: number } | null>(null);
  const [dragging, setDragging] = useState(false);

  const down = (event: PointerEvent<HTMLDivElement>) => {
    if (event.button !== 0) return;
    // Keeps the drag from selecting text on either side.
    event.preventDefault();
    event.currentTarget.setPointerCapture(event.pointerId);
    event.currentTarget.focus();
    drag.current = { x: event.clientX, size };
    setDragging(true);
  };
  const move = (event: PointerEvent<HTMLDivElement>) => {
    const start = drag.current;
    if (!start) return;
    const moved = event.clientX - start.x;
    onResize(start.size + (edge === "end" ? moved : -moved));
  };
  const up = () => {
    if (!drag.current) return;
    drag.current = null;
    setDragging(false);
    onDone();
  };
  const key = (event: KeyboardEvent<HTMLDivElement>) => {
    const next = keyWidth(event.key, event.shiftKey, size, limits, room, edge);
    if (next == null) return;
    event.preventDefault();
    if (next === "reset") onReset();
    else {
      onResize(next);
      onDone();
    }
  };

  return (
    // A focusable separator is the WAI pattern for a splitter, so it is a div with a role.
    <div
      role="separator"
      aria-orientation="vertical"
      aria-label={label}
      aria-valuemin={limits.min}
      // A default wider than the room allows still reads as in range until it is moved.
      aria-valuemax={Math.max(Math.round(size), room > 0 ? widest(limits, room) : limits.max)}
      aria-valuenow={Math.round(size)}
      aria-valuetext={`${Math.round(size)} pixels wide`}
      tabIndex={0}
      title="Drag to resize. Double-click to reset."
      className={className ? `${styles.handle} ${className}` : styles.handle}
      data-dragging={dragging || undefined}
      onPointerDown={down}
      onPointerMove={move}
      onPointerUp={up}
      onPointerCancel={up}
      onLostPointerCapture={up}
      onDoubleClick={onReset}
      onKeyDown={key}
    />
  );
}

/** The inline style that sets a CSS width variable, or nothing for the default. */
export function widthVar(name: string, width: number | null): CSSProperties | undefined {
  return width == null ? undefined : ({ [name]: `${width}px` } as CSSProperties);
}
