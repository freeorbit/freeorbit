import type { RequestView } from "@freeorbit/plugin-client";

import { today } from "../../../text/today.ts";
import { nextStep, timeline } from "./progressLines.ts";
import styles from "./Timeline.module.css";

/** A request's progress: a filled dot for each thing that happened, then a hollow dot for what comes next. */
export function Timeline({ view }: { view: RequestView }) {
  const next = nextStep(view, today());
  return (
    <ol className={styles.timeline} aria-label="Progress">
      {timeline(view).map((item, index) => (
        <li key={index}>
          {item.when && <span className={styles.when}>{item.when}</span>}
          <span className={styles.what}>{item.what}</span>
        </li>
      ))}
      <li className={next.late ? `${styles.next} ${styles.late}` : styles.next}>
        <span className={styles.what}>{next.what}</span>
      </li>
    </ol>
  );
}
