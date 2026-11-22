import type { ReactNode } from "react";

import { rowsClass } from "../../layout/Box/Box.tsx";
import styles from "./InfoList.module.css";

/**
 * Rows of a title, one supporting line, and a trailing status or quiet action.
 * `cards` spaces each row as its own card. `joined` stacks them in one panel.
 */
export function InfoList({
  variant = "cards",
  label,
  children,
}: {
  variant?: "cards" | "joined";
  label?: string;
  children: ReactNode;
}) {
  return (
    <ul className={`${styles.list} ${variant === "joined" ? rowsClass() : styles.cards}`} aria-label={label}>
      {children}
    </ul>
  );
}

/** One row of an info list: its title, a supporting line, and a trailing status or action. */
export function InfoRow({
  title,
  detail,
  trailing,
}: {
  title: ReactNode;
  detail?: ReactNode;
  trailing?: ReactNode;
}) {
  return (
    <li className={styles.row}>
      <div className={styles.text}>
        <div className={styles.title}>{title}</div>
        {detail && <div className={styles.detail}>{detail}</div>}
      </div>
      {trailing && <div className={styles.trailing}>{trailing}</div>}
    </li>
  );
}
