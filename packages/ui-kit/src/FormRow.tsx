import type { ReactNode } from "react";

import styles from "./FormRow.module.css";

/**
 * One setting, as KDE System Settings lays it out: the label with a colon on
 * the left, the control beside it, and its note underneath. Rows stack inside
 * a GroupBox. `off` dims a row that waits on another setting.
 */
export function FormRow({
  label,
  note,
  off = false,
  children,
}: {
  label: string;
  note?: ReactNode;
  off?: boolean;
  children: ReactNode;
}) {
  return (
    <div className={off ? `${styles.row} ${styles.off}` : styles.row}>
      <span className={styles.label}>{label ? `${label}:` : ""}</span>
      <div className={styles.field}>
        <div className={styles.control}>{children}</div>
        {note && <div className={styles.note}>{note}</div>}
      </div>
    </div>
  );
}
