import type { ReactNode } from "react";

import styles from "./FormRow.module.css";

/**
 * One setting, as KDE System Settings lays it out: the label with a colon on
 * the left, the control beside it, and its note underneath. Rows stack inside
 * a GroupBox. `off` dims a row that waits on another setting. `htmlFor` makes
 * the label name its field; `stack` puts what the row holds one under another,
 * as a field over its hint or its refused line (MOD-307).
 */
export function FormRow({
  label,
  note,
  off = false,
  htmlFor,
  stack = false,
  className,
  children,
}: {
  label: string;
  note?: ReactNode;
  off?: boolean;
  htmlFor?: string;
  stack?: boolean;
  className?: string;
  children: ReactNode;
}) {
  const classes = [styles.row, off ? styles.off : "", stack ? styles.stack : "", className ?? ""].filter(Boolean).join(" ");
  const text = label ? `${label}:` : "";
  return (
    <div className={classes}>
      {htmlFor ? (
        <label htmlFor={htmlFor} className={styles.label}>
          {text}
        </label>
      ) : (
        <span className={styles.label}>{text}</span>
      )}
      <div className={styles.field}>
        <div className={styles.control}>{children}</div>
        {note && <div className={styles.note}>{note}</div>}
      </div>
    </div>
  );
}
