import type { RequestRow, RequestView } from "@freeorbit/plugin-client";
import type { StatusState } from "@freeorbit/ui-kit";

import { shortDate } from "../../companyLines.ts";

// The words of Follow up (DR-12 to DR-15), shared by the list, the panel, and
// the overview, so they agree. What is offered is the backend's rule: these
// read its canRemind, canComplain, and complainFrom, never work them out (MOD-069).

/** Which letter Follow up is writing. */
export type FollowMode = "reminder" | "complaint";

/** What Follow up offers an open, sent request now: a reminder, a complaint, or nothing yet. */
export type FollowNext = "remind" | "complain" | null;

/** The next follow-up step of a row: a reminder first, a complaint from two weeks after it, or at once after a refusal (DR-12, DR-13). */
export function followNext(row: RequestRow, today: string): FollowNext {
  if (row.status === "refused") return row.canComplain ? "complain" : null;
  if (row.remindedOn) return row.canComplain && row.complainFrom && row.complainFrom <= today ? "complain" : null;
  if (row.canRemind && (row.lateDays != null || row.status === "answered-in-part")) return "remind";
  return null;
}

/** Where a sent request opens: the reminder when it is late with none sent, the complaint two weeks after one, else Wait (DR-12, DR-13). */
export function openingFollow(view: RequestView, today: string): FollowMode | null {
  const follow = view.follow;
  if (!view.sentOn || follow.closed || follow.complainedOn) return null;
  if (view.lateDays && follow.canRemind && !follow.remindedOn) return "reminder";
  if (follow.remindedOn && follow.canComplain && follow.complainFrom && follow.complainFrom <= today) return "complaint";
  return null;
}

/** A closed row's status: "Done · check 12 Jan", "Done", or "Given up" (dr-requests-closed). */
export function closedStatus(row: RequestRow): { text: string; state: StatusState } {
  if (row.closed === "given-up") return { text: "Given up", state: "skipped" };
  return { text: row.checkOn ? `Done · check ${shortDate(row.checkOn)}` : "Done", state: "done" };
}

/** Closed rows whose check day has come, the earliest first (DR-15). */
export function checksDue(rows: RequestRow[], today: string): RequestRow[] {
  return rows
    .filter((row) => row.closed && row.checkOn && row.checkOn <= today)
    .sort((a, b) => ((a.checkOn ?? "") < (b.checkOn ?? "") ? -1 : 1));
}

/** The overview's Closed line: "None", "4", "4, one check due 12 Jan", or "4, 2 checks, the next 12 Jan" (dr-overview). */
export function closedLine(rows: RequestRow[]): { text: string; state: StatusState } {
  const closed = rows.filter((row) => row.closed);
  if (closed.length === 0) return { text: "None", state: "none" };
  const checks = closed
    .map((row) => row.checkOn)
    .filter((on): on is string => Boolean(on))
    .sort();
  const first = checks[0];
  if (!first) return { text: String(closed.length), state: "done" };
  const which = checks.length === 1 ? "one check due" : `${checks.length} checks, the next`;
  return { text: `${closed.length}, ${which} ${shortDate(first)}`, state: "done" };
}

/** The overview's button on a request that needs a follow-up: "Remind X", "Complain about X", or "Open X". */
export function followAction(row: RequestRow, today: string): string {
  const next = followNext(row, today);
  const name = row.company.name;
  return next === "remind" ? `Remind ${name}` : next === "complain" ? `Complain about ${name}` : `Open ${name}`;
}

/** A Follow up step line on the overview: "Late. Send a reminder.", "Complain to the regulator." after a reminder, or the list's own status. */
export function followStep(row: RequestRow, today: string, listStatus: { text: string; state: StatusState }) {
  const next = followNext(row, today);
  // The list's own status says enough for a part answer or a refusal; a late one gets its next step (dr-overview).
  if (next === "remind" && row.lateDays != null) return { text: "Late. Send a reminder.", state: "waiting" as const };
  if (next === "complain" && row.remindedOn) return { text: "Complain to the regulator.", state: "waiting" as const };
  if (row.complainedOn) return { text: "Complaint sent", state: "progress" as const };
  if (row.remindedOn) return { text: "Reminder sent", state: "progress" as const };
  return listStatus;
}

