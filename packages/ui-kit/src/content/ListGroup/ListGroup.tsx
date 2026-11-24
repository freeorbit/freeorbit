import type { ReactNode } from "react";

import { Rows } from "../../layout/Box/Box.tsx";
import { WindowedRows, type WindowedItems } from "../../layout/WindowedRows/WindowedRows.tsx";
import { Icon } from "../Icon/Icon.tsx";
import styles from "./ListGroup.module.css";

/**
 * One group of a list-detail list (MOD-100): a head that opens and closes
 * the group, with its name and count, and its rows below in one framed box,
 * as the frames' `.rows`. Each row is a `SelectableRow flat`. `head` takes
 * the head's place, such as reorder arrows, and the group stays open.
 *
 * Children are for a short group. A group that can pass 500 rows takes `rows` in place of them, and
 * builds only the rows in view of the list's scroll box (D-DS-138,
 * PERF-WINDOW); its look is the same.
 */
export function ListGroup<T>({
  label,
  count,
  collapsed = false,
  onToggle,
  head,
  rows,
  children,
}: {
  label: string;
  count: number;
  collapsed?: boolean;
  onToggle?: () => void;
  head?: ReactNode;
  rows?: WindowedItems<T>;
  children?: ReactNode;
}) {
  return (
    <div className={styles.group}>
      {head ?? (
        <button type="button" className={styles.head} aria-expanded={!collapsed} onClick={onToggle}>
          <Icon name={collapsed ? "next" : "expanded"} size="small" />
          <span className={styles.label}>{label}</span>
          <span className={styles.count}>{count}</span>
        </button>
      )}
      {!collapsed && rows && <WindowedRows role="listbox" aria-label={label} className={styles.rows} {...rows} />}
      {!collapsed && !rows && (
        <Rows role="listbox" aria-label={label} className={styles.rows}>
          {children}
        </Rows>
      )}
    </div>
  );
}
