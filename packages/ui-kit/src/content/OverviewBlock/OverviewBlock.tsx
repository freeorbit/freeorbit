import type { ReactNode } from "react";

import { Icon, type IconName } from "../Icon/Icon.tsx";
import { Status, type StatusState } from "../../feedback/Status/Status.tsx";
import styles from "./OverviewBlock.module.css";

export interface OverviewStep {
  label: string;
  status: string;
  /** Where the step stands. Without it the status is plain text, such as a count. */
  state?: StatusState;
}

export interface OverviewBlockProps {
  title: string;
  /** The part's icon, set into the frame beside its title. */
  icon?: IconName;
  status: string;
  state: StatusState;
  /** The one part marked "Suggested next". */
  suggested?: boolean;
  /** A short muted line at the right of the frame line, such as "2 more due later". */
  aside?: ReactNode;
  summary: ReactNode;
  steps: OverviewStep[];
  action: ReactNode;
  note: ReactNode;
}

/**
 * One part of a plugin overview, as a Breeze group box: the title, its status,
 * and Suggested next sit in the top edge of the frame, then the steps and the
 * main action.
 */
export function OverviewBlock({
  title,
  icon,
  status,
  state,
  suggested = false,
  aside,
  summary,
  steps,
  action,
  note,
}: OverviewBlockProps) {
  return (
    <section className={suggested ? `${styles.block} ${styles.suggested}` : styles.block}>
      <div className={styles.legend}>
        <h2 className={styles.title}>
          {icon && <Icon name={icon} size="medium" />}
          {title}
        </h2>
        <span className={styles.onFrame}>
          <Status state={state}>{status}</Status>
        </span>
        {aside && !suggested && <span className={`${styles.onFrame} ${styles.aside}`}>{aside}</span>}
        {suggested && <span className={`${styles.onFrame} ${styles.suggestedLabel}`}>Suggested next</span>}
      </div>
      <div className={styles.summary}>{summary}</div>
      <ul className={styles.steps}>
        {steps.map((step) => (
          <li key={step.label} className={styles.step}>
            <span>{step.label}</span>
            <span className={styles.stepStatus}>
              {step.state ? <Status state={step.state}>{step.status}</Status> : step.status}
            </span>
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
