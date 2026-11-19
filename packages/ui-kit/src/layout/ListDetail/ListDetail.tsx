import type { ReactNode } from "react";

import { useScrollFade } from "../../hooks/useScrollFade.ts";
import { type SplitPane, SplitPanes } from "../SplitPanes/SplitPanes.tsx";
import styles from "./ListDetail.module.css";

/**
 * A grouped list on the left and the selected item on the right. `tight` is
 * the frames' "panel tight": less padding, for a detail that holds a long form.
 * The edge between them drags to widen the list, kept as `pane.id` (D-DS-041).
 */
export function ListDetail({
  pane,
  list,
  detail,
  tight = false,
}: {
  pane: SplitPane;
  list: ReactNode;
  detail: ReactNode;
  tight?: boolean;
}) {
  const listFade = useScrollFade<HTMLDivElement>();
  const detailFade = useScrollFade<HTMLDivElement>();
  return (
    <SplitPanes
      pane={pane}
      className={styles.split}
      start={
        <div ref={listFade} className={styles.list}>
          {list}
        </div>
      }
      end={
        <div ref={detailFade} className={tight ? `${styles.detail} ${styles.tight}` : styles.detail}>
          {detail}
        </div>
      }
    />
  );
}
