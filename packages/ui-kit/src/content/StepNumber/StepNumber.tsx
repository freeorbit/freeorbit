import type { ReactNode } from "react";

import styles from "./StepNumber.module.css";

/** A step's number in a circle, the frames' `.badge`, beside a numbered step's words. */
export function StepNumber({ children }: { children: ReactNode }) {
  return (
    <span className={styles.number} aria-hidden="true">
      {children}
    </span>
  );
}
