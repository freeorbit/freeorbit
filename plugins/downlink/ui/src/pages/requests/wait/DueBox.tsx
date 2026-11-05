import { useState } from "react";

import type { RequestView } from "@freeorbit/plugin-client";

import { mediumDate } from "../../companyLines.ts";
import { today } from "../../today.ts";
import { ChangeDates } from "./ChangeDates.tsx";
import { dueCount, dueRuleLine, gotLine } from "./dueLines.ts";
import styles from "../Requests.module.css";

/** When the answer is due, the rule in words, and "Change the dates" (DR-08, DR-09). */
export function DueBox({
  view,
  onView,
  words,
}: {
  view: RequestView;
  onView: (next: RequestView) => void;
  /** Words in place of the rule, such as why an extension stops at the law's limit. */
  words?: string;
}) {
  const [open, setOpen] = useState(false);
  const line = view.deadline;
  // The frames show days left or late only beside the rule, not beside other words.
  const count = words ? null : dueCount(view, today());

  return (
    <div>
      <div className={styles.dueBox}>
        <div>
          <div className={styles.dueLabel}>Due</div>
          <div className={styles.dueValue}>{line?.due ? mediumDate(line.due) : line ? "Paused" : "No due date"}</div>
        </div>
        {count && (
          <div>
            <div className={styles.dueLabel}>{count.label}</div>
            <div className={count.label === "Late" ? styles.dueLate : styles.dueLeft}>{count.value}</div>
          </div>
        )}
        <div className={styles.dueWords}>{words ?? (line ? `${dueRuleLine(view.periods)} ${gotLine(view)}` : dueRuleLine(null))}</div>
        {!open && !words && (
          <button type="button" className={styles.link} onClick={() => setOpen(true)}>
            Change the dates
          </button>
        )}
      </div>
      {open && <ChangeDates view={view} onView={onView} onClose={() => setOpen(false)} />}
    </div>
  );
}
