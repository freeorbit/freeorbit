import type { ReactNode } from "react";

import styles from "./ListDetail.module.css";

/**
 * A grouped list on the left and the selected item on the right. `tight` is
 * the frames' "panel tight": less padding, for a detail that holds a long form.
 */
export function ListDetail({ list, detail, tight = false }: { list: ReactNode; detail: ReactNode; tight?: boolean }) {
  return (
    <div className={styles.split}>
      <div className={styles.list}>{list}</div>
      <div className={tight ? `${styles.detail} ${styles.tight}` : styles.detail}>{detail}</div>
    </div>
  );
}
