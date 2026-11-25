import { cloneElement, useCallback, useLayoutEffect, useRef, type HTMLAttributes, type Key, type ReactElement, type ReactNode, type Ref } from "react";

import { useRowWindow } from "../../hooks/useRowWindow.ts";
import { RowsFoot, RowsHead, rowsClass } from "../Box/Box.tsx";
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

/** The element a bare windowed list is, and so the tag of its rows' room. */
type ListTag = "div" | "ul" | "ol";

/**
 * A list that can pass 500 rows, drawn by the page's own markup (D-DS-138,
 * PERF-WINDOW): only the rows in view are built. `renderRow` gives one row
 * element, such as the page's `li` or `div` with its class; the list adds its
 * key, a ref to measure it, and its place. The rows scrolled away are held by
 * an empty element of the row's tag, marked `data-gap`, so a page's row rule
 * can pass over it. `listRef` gets the list element too, such as a fade's.
 */
export function WindowedList<T>({
  as = "div",
  items,
  rowKey,
  renderRow,
  estimate,
  reveal,
  listRef,
  className,
  empty,
  ...rest
}: Omit<WindowedItems<T>, "renderRow"> & {
  renderRow: (item: T) => ReactElement<{ ref?: Ref<Element> }>;
  as?: ListTag;
  listRef?: (node: HTMLElement | null) => void;
  className?: string;
  empty?: ReactNode;
} & Omit<HTMLAttributes<HTMLElement>, "children" | "className" | "style">) {
  const list = useRef<HTMLElement | null>(null);
  const setList = useCallback(
    (node: HTMLElement | null) => {
      list.current = node;
      listRef?.(node);
    },
    [listRef],
  );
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
  const Gap = as === "div" ? "div" : "li";
  const Tag = as;
  return (
    <Tag ref={setList} className={[styles.windowed, className].filter(Boolean).join(" ")} {...rest}>
      {items.length === 0 && empty}
      {slots.before > 0 && <Gap aria-hidden="true" data-gap="" style={{ height: slots.before }} />}
      {slots.shown.map((slot) => {
        const item = items[slot.index];
        if (item === undefined) return null;
        return cloneElement(renderRow(item), {
          key: rowKey(item),
          ref: slots.measure,
          "data-index": slot.index,
          "data-reveal": slot.index === at ? "" : undefined,
        } as Record<string, unknown>);
      })}
      {slots.after > 0 && <Gap aria-hidden="true" data-gap="" style={{ height: slots.after }} />}
    </Tag>
  );
}

/**
 * `Rows` for a list that can pass 500 rows (D-DS-138, PERF-WINDOW): the same
 * frame and lines, but only the rows in view are built, so a long list costs
 * what is on screen. The page gives it a height, as it would `Rows`, or lets
 * it scroll with the box around it. `empty` shows in the frame when there are
 * no items. Other attributes, such as a role, go on the list.
 *
 * `head` and `foot` are the frame's strips (D-DS-146), above and below the
 * rows, as `RowsHead` and `RowsFoot` draw them; `headTitle` is a head that
 * names the list. `bodyClassName` gives the rows' box a scroll; with a strip,
 * the strips stay in view.
 */
export function WindowedRows<T>({
  renderRow,
  plain,
  className,
  head,
  headTitle = false,
  foot,
  bodyClassName,
  ...rest
}: WindowedItems<T> & {
  plain?: boolean;
  className?: string;
  head?: ReactNode;
  headTitle?: boolean;
  foot?: ReactNode;
  bodyClassName?: string;
  empty?: ReactNode;
  /** Gets the rows' box too, such as a scroll fade's. */
  listRef?: (node: HTMLElement | null) => void;
} & Omit<HTMLAttributes<HTMLDivElement>, "children" | "className" | "style">) {
  const draw = (item: T) => <div>{renderRow(item)}</div>;
  if (head === undefined && foot === undefined) {
    return <WindowedList {...rest} className={[rowsClass(plain), className, bodyClassName].filter(Boolean).join(" ")} renderRow={draw} />;
  }
  return (
    <div className={[rowsClass(plain), styles.frame, className].filter(Boolean).join(" ")}>
      {head !== undefined && <RowsHead heading={headTitle}>{head}</RowsHead>}
      <WindowedList {...rest} className={[styles.body, bodyClassName].filter(Boolean).join(" ")} renderRow={draw} />
      {foot !== undefined && <RowsFoot>{foot}</RowsFoot>}
    </div>
  );
}
