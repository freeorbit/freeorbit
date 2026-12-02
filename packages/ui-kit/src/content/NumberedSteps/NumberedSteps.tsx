import type { ReactNode } from "react";

import { StepNumber } from "../StepNumber/StepNumber.tsx";
import styles from "./NumberedSteps.module.css";

/**
 * Steps to follow in order, each with its number in a circle (MOD-306). A
 * page places the list with its own class, setting `--steps-margin` and
 * `--steps-gap` there.
 */
export function NumberedSteps({ className, children }: { className?: string; children: ReactNode }) {
  return <ol className={className ? `${styles.steps} ${className}` : styles.steps}>{children}</ol>;
}

/**
 * One step: its number, then what the step says and holds. `inline` sets the
 * step's buttons and hints in one wrapping line beside its number, as Tell's
 * guided steps are.
 */
export function NumberedStep({ number, inline = false, children }: { number: number; inline?: boolean; children: ReactNode }) {
  return (
    <li className={inline ? `${styles.step} ${styles.inline}` : styles.step}>
      <StepNumber>{number}</StepNumber>
      {inline ? children : <div className={styles.body}>{children}</div>}
    </li>
  );
}
