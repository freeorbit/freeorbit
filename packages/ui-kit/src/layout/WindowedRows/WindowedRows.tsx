import { useLayoutEffect, useRef, type HTMLAttributes, type Key, type ReactNode } from "react";

import { useRowWindow } from "../../hooks/useRowWindow.ts";
import { rowsClass } from "../Box/Box.tsx";
import styles from "./WindowedRows.module.css";

/** What a windowed list takes, apart from its frame: the rows, and how to draw one. */
export interface WindowedItems<T> {
  items: T[];
  rowKey: (item: T) => Key;
  renderRow: (item: T) => ReactNode;
  /** About how tall one row is, in pixels, until it is measured. */
  estimate: number;
  /** The key of a row to scroll into view whenever it changes, such as the selected row. */
  reveal?: Key;
}

/**
 * `Rows` for a list that can pass 500 rows (D-DS-138, PERF-WINDOW): the same
 * frame and lines, but only the rows in view are built, so a long list costs
 * what is on screen. The page gives it a height, as it would `Rows`, or lets
 * it scroll with the box around it. `empty` shows in the frame when there are
 * no items. Other attributes, such as a role, go on the frame.
 */
export function WindowedRows<T>({
  items,
  rowKey,
  renderRow,
  estimate,
  reveal,
  plain,
  className,
  empty,
  ...rest
}: WindowedItems<T> & {
  plain?: boolean;
  className?: string;
  empty?: ReactNode;
} & Omit<HTMLAttributes<HTMLDivElement>, "children" | "className" | "style">) {
  const list = useRef<HTMLDivElement>(null);
  const slots = useRowWindow(items.length, list, estimate);
  const { reveal: scrollTo, ready } = slots;
  // Scrolls to the row named, once each time the name changes or the row
  // first shows up in the list. Once the window is worked out: a row already
  // built is brought into view only as far as needed, so a row in view does
  // not move the list; a row outside the built ones is jumped to by its
  // estimated place, then brought into view by its real one once built.
  const at = reveal === undefined ? -1 : items.findIndex((item) => rowKey(item) === reveal);
  const found = at >= 0;
  const pending = useRef(false);
  const jumped = useRef(false);
  // Runs before the effect below in the same commit, so a new name is acted on at once.
  useLayoutEffect(() => {
    pending.current = found;
    jumped.current = false;
  }, [reveal, found]);
  useLayoutEffect(() => {
    if (!pending.current || !ready || slots.shown.length === 0) return;
    const row = list.current?.querySelector(":scope > [data-reveal]");
    if (row) {
      pending.current = false;
      row.scrollIntoView({ block: "nearest" });
    } else if (!jumped.current) {
      jumped.current = true;
      scrollTo(at);
    }
  });
  return (
    <div ref={list} className={[rowsClass(plain), styles.windowed, className].filter(Boolean).join(" ")} {...rest}>
      {items.length === 0 && empty}
      {slots.before > 0 && <div aria-hidden="true" style={{ height: slots.before }} />}
      {slots.shown.map((slot) => {
        const item = items[slot.index];
        return item === undefined ? null : (
          <div key={rowKey(item)} data-index={slot.index} data-reveal={slot.index === at ? "" : undefined} ref={slots.measure}>
            {renderRow(item)}
          </div>
        );
      })}
      {slots.after > 0 && <div aria-hidden="true" style={{ height: slots.after }} />}
    </div>
  );
}
