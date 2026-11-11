import type { ReactNode } from "react";

import styles from "./BlockGrid.module.css";

/** Overview blocks two by two, or one column below the breakpoint (APP-25). */
export function BlockGrid({ children }: { children: ReactNode }) {
  return <div className={styles.grid}>{children}</div>;
}
