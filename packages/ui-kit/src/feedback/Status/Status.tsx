import type { ReactNode } from "react";

import { Icon } from "../../content/Icon/Icon.tsx";
import styles from "./Status.module.css";

/** Where something stands. Each state has its own icon and color (docs/design/design-system.md, "Color"). */
export type StatusState = "done" | "progress" | "waiting" | "failed" | "none" | "skipped";

/** A status as an icon and a word in the state's color. Color is never the only signal. */
export function Status({ state, children }: { state: StatusState; children: ReactNode }) {
  return (
    <span className={`${styles.status} ${styles[state]}`}>
      <Icon name={state} size="small" />
      <span>{children}</span>
    </span>
  );
}
