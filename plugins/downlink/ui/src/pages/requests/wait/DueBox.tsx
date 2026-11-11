import { useState } from "react";

import type { RequestView } from "@freeorbit/plugin-client";

import { shortDate } from "../../../text/dates.ts";
import { today } from "../../../text/today.ts";
import { RightsAsk } from "../assistant.tsx";
import { ChangeDates } from "./ChangeDates.tsx";
import { dueCount, dueRuleLine, gotLine } from "./dueLines.ts";
import stepStyles from "./Wait.module.css";
import { Button, Inset } from "@freeorbit/ui-kit";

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
      <Inset className={stepStyles.dueBox}>
        <div>
          <div className={stepStyles.dueLabel}>Due</div>
          <div className={stepStyles.dueValue}>{line?.due ? shortDate(line.due) : line ? "Paused" : "No due date"}</div>
        </div>
        {count && (
          <div>
            <div className={stepStyles.dueLabel}>{count.label}</div>
            <div className={count.label === "Late" ? stepStyles.dueLate : stepStyles.dueLeft}>{count.value}</div>
          </div>
        )}
        <div className={stepStyles.dueWords}>{words ?? (line ? `${dueRuleLine(view.periods)} ${gotLine(view)}` : dueRuleLine(null))}</div>
        <RightsAsk id={view.id} step="wait" inline />
        {!open && !words && (
          <Button variant="text" size="small" onClick={() => setOpen(true)}>
            Change the dates
          </Button>
        )}
      </Inset>
      {open && <ChangeDates view={view} onView={onView} onClose={() => setOpen(false)} />}
    </div>
  );
}
