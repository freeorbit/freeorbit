import type { ReactNode } from "react";

import styles from "./SelectableRow.module.css";

/** One row in a list-detail list: a name, one supporting line, and a trailing status. */
export function SelectableRow({
  title,
  detail,
  leading,
  trailing,
  selected = false,
  flat = false,
  onSelect,
}: {
  title: ReactNode;
  detail?: ReactNode;
  /** An icon before the name, such as a plugin's own icon in the catalog. */
  leading?: ReactNode;
  trailing?: ReactNode;
  selected?: boolean;
  /** No card of its own, for rows that sit inside one list panel. */
  flat?: boolean;
  onSelect: () => void;
}) {
  const classes = [styles.row, flat && styles.flat, selected && styles.selected].filter(Boolean).join(" ");
  return (
    <button
      type="button"
      role="option"
      aria-selected={selected}
      className={classes}
      onClick={onSelect}
    >
      {leading && <span className={styles.leading}>{leading}</span>}
      <span className={styles.text}>
        <span className={styles.title}>{title}</span>
        {detail && <span className={styles.detail}>{detail}</span>}
      </span>
      {trailing && <span className={styles.trailing}>{trailing}</span>}
    </button>
  );
}
