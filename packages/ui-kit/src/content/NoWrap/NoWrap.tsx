import type { ReactNode } from "react";

import styles from "./NoWrap.module.css";

/** Words that stay on one line inside running text, such as a date. */
export function NoWrap({ children }: { children: ReactNode }) {
  return <span className={styles.nowrap}>{children}</span>;
}
