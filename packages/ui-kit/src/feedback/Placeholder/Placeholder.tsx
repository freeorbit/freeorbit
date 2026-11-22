import type { ReactNode } from "react";

import { Icon, type IconName } from "../../content/Icon/Icon.tsx";
import { Progress } from "../Progress/Progress.tsx";
import styles from "./Placeholder.module.css";

export type PlaceholderState = "empty" | "loading" | "failed" | "paused";

export interface PlaceholderProps {
  state: PlaceholderState;
  /** What the list holds, for `empty`. Failed and paused have their own icons, and loading has none. */
  icon?: IconName;
  /** What is missing, what failed, or what is paused. Loading has no title. */
  title?: string;
  /** The second line: how to get it, the reason, or what is kept. For loading, the one line, such as "Reading your archive…". */
  children: ReactNode;
  /** At most one main action, and for `failed` one text button beside it. */
  action?: ReactNode;
}

/**
 * What a pane shows in place of its content when it has nothing to list, is
 * loading, has failed, or is paused (D-DS-067, docs/design/pieces/feedback.md).
 * One per pane, never beside a list that has rows. Failed is announced as an
 * alert, and the others as a status.
 */
export function Placeholder({ state, icon, title, children, action }: PlaceholderProps) {
  const mark = state === "failed" ? "failed" : state === "paused" ? "paused" : state === "empty" ? icon : undefined;
  return (
    <div className={`${styles.placeholder} ${styles[state] ?? ""}`} role={state === "failed" ? "alert" : "status"}>
      {state === "loading" && <Progress label="Loading" busy decorative className={styles.bar} />}
      {mark && (
        <span className={styles.icon}>
          <Icon name={mark} size="large" />
        </span>
      )}
      {state !== "loading" && title && <p className={styles.title}>{title}</p>}
      <p className={styles.text}>{children}</p>
      {state !== "loading" && action && <div className={styles.actions}>{action}</div>}
    </div>
  );
}
