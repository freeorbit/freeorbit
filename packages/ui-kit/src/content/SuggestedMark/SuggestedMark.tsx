import type { ReactNode } from "react";

import { Icon } from "../Icon/Icon.tsx";
import styles from "./SuggestedMark.module.css";

/**
 * Suggested's lightbulb in the accent, with its words when given, such as
 * "Suggested first" (D-DS-159). One piece for every place Suggested shows, so
 * they cannot drift apart (MOD-327). The words take their place's color.
 */
export function SuggestedMark({ children }: { children?: ReactNode }) {
  return (
    <span className={styles.mark}>
      <Icon name="suggested" tone="accent" />
      {children}
    </span>
  );
}
