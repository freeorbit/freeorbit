import type { ReactNode } from "react";

import type { IconName } from "../Icon/Icon.tsx";
import { GroupBox } from "../../layout/GroupBox/GroupBox.tsx";
import { Status, type StatusState } from "../../feedback/Status/Status.tsx";
import { SuggestedMark } from "../SuggestedMark/SuggestedMark.tsx";
import { useTurnedOn } from "../../hooks/motion.ts";
import styles from "./OverviewBlock.module.css";

/** How long a part that just turned Done keeps its glow class: the glow, then still. */
const MILESTONE_MS = 600;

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
  // A part turning Done while shown glows once: a milestone, with its Done tag as the words (D-DS-170).
  const milestone = useTurnedOn(state === "done", MILESTONE_MS);
  return (
    <GroupBox
      title={title}
      icon={icon}
      tag={<Status state={state}>{status}</Status>}
      end={
        suggested ? <span className={styles.suggestedLabel}><SuggestedMark>Suggested next</SuggestedMark></span> : aside ? <span className={styles.aside}>{aside}</span> : undefined
      }
      accent={suggested}
      className={milestone ? `${styles.block} ${styles.milestone}` : styles.block}
    >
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
    </GroupBox>
  );
}
