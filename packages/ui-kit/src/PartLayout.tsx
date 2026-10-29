import type { ReactNode } from "react";

import styles from "./PartLayout.module.css";

export interface PartStep<Id extends string> {
  id: Id;
  title: string;
  note: string;
  /** Done, or waiting on the user: the note uses the accent. */
  accent?: boolean;
}

/**
 * A part page: its steps on the left, with their status, and the open step
 * on the right. Below the breakpoint the steps become a scrolling row above
 * the open step (APP-25). `aside` sits after the steps, such as the archive
 * box on Prepare.
 */
export function PartLayout<Id extends string>({
  steps,
  open,
  onOpen,
  aside,
  children,
}: {
  steps: PartStep<Id>[];
  open: Id;
  onOpen: (id: Id) => void;
  aside?: ReactNode;
  children: ReactNode;
}) {
  return (
    <div className={styles.layout}>
      <div className={styles.steps}>
        {steps.map((item) => (
          <button
            key={item.id}
            type="button"
            aria-current={open === item.id ? "step" : undefined}
            className={open === item.id ? `${styles.step} ${styles.stepOpen}` : styles.step}
            onClick={() => onOpen(item.id)}
          >
            <span className={styles.stepTitle}>{item.title}</span>
            <span className={item.accent ? `${styles.stepNote} ${styles.stepNoteAccent}` : styles.stepNote}>
              {item.note}
            </span>
          </button>
        ))}
        {aside && <div className={styles.aside}>{aside}</div>}
      </div>
      <section className={styles.detail}>{children}</section>
    </div>
  );
}
