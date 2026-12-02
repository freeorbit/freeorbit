import type { ReactNode } from "react";

import { insetClass } from "../../layout/Box/Box.tsx";
import styles from "./ConsequenceList.module.css";

/**
 * What a confirm's action does, as a labelled list in the Inset well (D-DS-144,
 * UI-037): `danger` for what goes or cannot be undone, `kept` for what stays,
 * `plain` for what simply happens. Its items are `li`s.
 */
export function ConsequenceList({
  label,
  tone,
  children,
}: {
  label: ReactNode;
  tone: "danger" | "kept" | "plain";
  children: ReactNode;
}) {
  return (
    <>
      <p className={`${styles.label} ${styles[tone]}`}>{label}</p>
      <ul className={insetClass(false, styles.list)}>{children}</ul>
    </>
  );
}
