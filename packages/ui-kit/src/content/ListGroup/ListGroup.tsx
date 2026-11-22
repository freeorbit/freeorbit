import type { ReactNode } from "react";

import { Rows } from "../../layout/Box/Box.tsx";
import { Icon } from "../Icon/Icon.tsx";
import styles from "./ListGroup.module.css";

/**
 * One group of a list-detail list (MOD-100): a head that opens and closes
 * the group, with its name and count, and its rows below in one framed box,
 * as the frames' `.rows`. Each row is a `SelectableRow flat`. `head` takes
 * the head's place, such as reorder arrows, and the group stays open.
 */
export function ListGroup({
  label,
  count,
  collapsed = false,
  onToggle,
  head,
  children,
}: {
  label: string;
  count: number;
  collapsed?: boolean;
  onToggle?: () => void;
  head?: ReactNode;
  children: ReactNode;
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
      {!collapsed && (
        <Rows role="listbox" aria-label={label} className={styles.rows}>
          {children}
        </Rows>
      )}
    </div>
  );
}
