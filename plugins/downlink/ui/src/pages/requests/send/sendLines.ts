import type { Due, SentBy } from "@freeorbit/plugin-client";

import { mediumDate } from "../../companyLines.ts";

/** Each way a company takes requests, as the Send step names it (DR-08). */
export const WAY_LABEL: Record<SentBy, string> = { email: "By email", form: "Web form", post: "By post" };

/** The line under "Sent on": when the company gets it, and when it is due. */
export function dueLine(byHand: boolean, due: Due | null, by: SentBy, sentToday: boolean): string {
  const lead = sentToday ? "Today. " : "";
  if (byHand) return `${lead}No due date is worked out for a request by hand.`;
  if (!due) return lead.trim();
  if (by === "post") {
    return `${lead}By post it should arrive by ${mediumDate(due.received)}, a guess, so it is due ${mediumDate(due.due)}.`;
  }
  return `${lead}For email and web forms, the company gets it the same day, so it is due ${mediumDate(due.due)}.`;
}
