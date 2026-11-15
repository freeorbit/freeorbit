import { useEffect, useRef, type ReactNode } from "react";

import { useScrollFade } from "../../hooks/useScrollFade.ts";

import { Icon, type IconName } from "../../content/Icon/Icon.tsx";
import { Status, type StatusState } from "../../feedback/Status/Status.tsx";
import styles from "./PartLayout.module.css";

export interface PartStep<Id extends string> {
  id: Id;
  title: string;
  note: string;
  /** Where the step stands. The note then shows as a status with its icon. */
  state?: StatusState;
  icon?: IconName;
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
  // In the scrolling row, the open step may start out of view.
  const openStep = useRef<HTMLButtonElement>(null);
  const detailFade = useScrollFade<HTMLElement>();
  useEffect(() => {
    openStep.current?.scrollIntoView({ block: "nearest", inline: "nearest" });
  }, [open]);

  return (
    <div className={styles.layout}>
      <div className={styles.steps}>
        {steps.map((item) => (
          <button
            key={item.id}
            ref={open === item.id ? openStep : undefined}
            type="button"
            aria-current={open === item.id ? "step" : undefined}
            className={open === item.id ? `${styles.step} ${styles.stepOpen}` : styles.step}
            onClick={() => onOpen(item.id)}
          >
            <span className={styles.stepTitle}>
              {item.icon && <Icon name={item.icon} size="medium" />}
              {item.title}
            </span>
            <span className={styles.stepNote}>
              {item.state ? <Status state={item.state}>{item.note}</Status> : item.note}
            </span>
          </button>
        ))}
        {aside && <div className={styles.aside}>{aside}</div>}
      </div>
      <section ref={detailFade} className={styles.detail}>
        {children}
      </section>
    </div>
  );
}
