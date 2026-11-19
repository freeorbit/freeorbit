import type { MonthSpend } from "@freeorbit/plugin-client";
import { FormRow } from "@freeorbit/ui-kit";

import styles from "./Settings.module.css";
import own from "./ClaudeGroup.module.css";

/** "November" from "2026-11", in the user's language. */
function monthName(month: string): string {
  const [year = 1970, number = 1] = month.split("-").map(Number);
  return new Date(year, number - 1, 1).toLocaleString(undefined, { month: "long" });
}

function dollars(cents: number): string {
  return `$${(cents / 100).toFixed(2)}`;
}

/** The spend line's note: where the numbers come from, and any estimate in them. */
function spendNote(shown: MonthSpend[], removed: boolean): string {
  const estimate = shown.find((month) => month.estimatedCents > 0);
  const parts = [removed ? "Kept after the key was removed." : "Counted from Claude's replies, in your local months."];
  if (estimate) {
    parts.push(`${dollars(estimate.estimatedCents)} of ${monthName(estimate.month)} is an estimate, for a reply that was cut off.`);
  }
  parts.push("Your Claude console holds the true bill.");
  return parts.join(" ");
}

/** Claude's "Spent here" row: this month and the one before, or nothing when nothing was spent. */
export function SpendRow({ shown, removed }: { shown: MonthSpend[]; removed: boolean }) {
  if (shown.length === 0) return null;
  return (
    <FormRow label="Spent here" note={spendNote(shown, removed)}>
      <div className={styles.buttons}>
        {shown.map((month, index) => (
          <span key={month.month} className={index === 0 ? own.current : own.earlier}>
            {monthName(month.month)} {dollars(month.cents)}
          </span>
        ))}
      </div>
    </FormRow>
  );
}
