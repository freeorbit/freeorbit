import type { ReactNode } from "react";

import styles from "./RefusedLine.module.css";

export interface RefusedLineProps {
  /** What is wrong, and what would be taken. */
  children: ReactNode;
  /** False where the line is one of many, such as a table's rows, or follows what is being typed. */
  announce?: boolean;
  /** Where the page puts the line: a margin or a grid column, never its look. */
  className?: string;
}

/**
 * Why a value or an action was refused, with the "!" mark, under what was
 * refused (D-DS-102, docs/design/pieces/feedback.md). Announced as an alert
 * unless `announce` is false. What failed on its own is an ErrorLine.
 */
export function RefusedLine({ children, announce = true, className }: RefusedLineProps) {
  return (
    <p role={announce ? "alert" : undefined} className={className ? `${styles.line} ${className}` : styles.line}>
      <span className={styles.mark} aria-hidden="true">
        !
      </span>
      <span className={styles.words}>{children}</span>
    </p>
  );
}
