import type { ReactNode } from "react";

import styles from "./SelectableRow.module.css";

/** One row in a list-detail list: a name, one supporting line, and a trailing status. */
export function SelectableRow({
  title,
  detail,
  trailing,
  selected = false,
  onSelect,
}: {
  title: ReactNode;
  detail?: ReactNode;
  trailing?: ReactNode;
  selected?: boolean;
  onSelect: () => void;
}) {
  return (
    <button
      type="button"
      role="option"
      aria-selected={selected}
      className={selected ? `${styles.row} ${styles.selected}` : styles.row}
      onClick={onSelect}
    >
      <span className={styles.text}>
        <span className={styles.title}>{title}</span>
        {detail && <span className={styles.detail}>{detail}</span>}
      </span>
      {trailing && <span className={styles.trailing}>{trailing}</span>}
    </button>
  );
}
