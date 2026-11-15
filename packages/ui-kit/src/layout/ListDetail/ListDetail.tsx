import type { ReactNode } from "react";

import { useScrollFade } from "../../hooks/useScrollFade.ts";
import styles from "./ListDetail.module.css";

/**
 * A grouped list on the left and the selected item on the right. `tight` is
 * the frames' "panel tight": less padding, for a detail that holds a long form.
 */
export function ListDetail({ list, detail, tight = false }: { list: ReactNode; detail: ReactNode; tight?: boolean }) {
  const listFade = useScrollFade<HTMLDivElement>();
  const detailFade = useScrollFade<HTMLDivElement>();
  return (
    <div className={styles.split}>
      <div ref={listFade} className={styles.list}>
        {list}
      </div>
      <div ref={detailFade} className={tight ? `${styles.detail} ${styles.tight}` : styles.detail}>
        {detail}
      </div>
    </div>
  );
}
