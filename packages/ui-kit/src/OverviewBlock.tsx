import type { ReactNode } from "react";

import { Pill } from "./Pill.tsx";
import styles from "./OverviewBlock.module.css";

export interface OverviewStep {
  label: string;
  status: string;
}

export interface OverviewBlockProps {
  title: string;
  status: string;
  /** The one part marked "Suggested next". */
  suggested?: boolean;
  summary: string;
  steps: OverviewStep[];
  action: ReactNode;
  note: ReactNode;
}

/** One part of a plugin overview: its status, its steps, and its main action. */
export function OverviewBlock({
  title,
  status,
  suggested = false,
  summary,
  steps,
  action,
  note,
}: OverviewBlockProps) {
  return (
    <section className={suggested ? `${styles.block} ${styles.suggested}` : styles.block}>
      <div className={styles.titleRow}>
        <h2 className={styles.title}>{title}</h2>
        <Pill tone={status === "Done" ? "accent" : "neutral"}>{status}</Pill>
        {suggested && <span className={styles.suggestedLabel}>Suggested next</span>}
      </div>
      <p className={styles.summary}>{summary}</p>
      <ul className={styles.steps}>
        {steps.map((step) => (
          <li key={step.label} className={styles.step}>
            <span>{step.label}</span>
            <span className={styles.stepStatus}>{step.status}</span>
          </li>
        ))}
      </ul>
      <div className={styles.footer}>
        {action}
        <div className={styles.note}>{note}</div>
      </div>
    </section>
  );
}
