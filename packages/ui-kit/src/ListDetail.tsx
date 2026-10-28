import type { ReactNode } from "react";

import styles from "./ListDetail.module.css";

/** A grouped list on the left and the selected item on the right. */
export function ListDetail({ list, detail }: { list: ReactNode; detail: ReactNode }) {
  return (
    <div className={styles.split}>
      <div className={styles.list}>{list}</div>
      <div className={styles.detail}>{detail}</div>
    </div>
  );
}
