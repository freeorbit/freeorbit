import type { ReactNode } from "react";

import styles from "./PinnedFoot.module.css";

/**
 * A pane's content with its foot kept at the bottom above the breakpoint, so a
 * long middle, such as a guide in `GuideTabs`, scrolls between the top and the
 * foot. When even the middle's least height does not fit, the middle scrolls
 * as one, and the foot stays in view (Q-149). Below the breakpoint the page scrolls as one (APP-25).
 */
export function PinnedFoot({ children, foot }: { children: ReactNode; foot: ReactNode }) {
  return (
    <div className={styles.column}>
      <div className={styles.middle}>{children}</div>
      <div className={styles.foot}>{foot}</div>
    </div>
  );
}
