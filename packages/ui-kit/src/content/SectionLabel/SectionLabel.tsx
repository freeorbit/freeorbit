import type { ReactNode } from "react";

import styles from "./SectionLabel.module.css";

/** The small uppercase label above a group, such as "Plugins" or "Built in". */
export function SectionLabel({ children }: { children: ReactNode }) {
  return <div className={styles.label}>{children}</div>;
}
