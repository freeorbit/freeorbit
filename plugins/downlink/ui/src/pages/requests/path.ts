import type { RequestView } from "@freeorbit/plugin-client";
import type { StatusState } from "@freeorbit/ui-kit";

import { dayMonth } from "../../text/dates.ts";
import { type FollowMode, openingFollow } from "./follow/followLines.ts";
import { rowStatus } from "./wait/progressLines.ts";

// The path along the top of an open request: what each stage says (DR-06 to DR-15).

/** The steps before a letter is sent. */
export type Stage = "ask" | "letter" | "send";

/** The Wait stage of a closed request: how the company last answered by date, or that it did not (dr-requests-closed). */
export function closedWait(view: RequestView): { text: string; state: StatusState } {
  const byDate = [...view.events].sort((a, b) => (a.on === b.on ? a.id - b.id : a.on < b.on ? -1 : 1));
  const last = byDate.reverse().find((event) => event.kind === "answered" || event.kind === "refused");
  if (last?.kind === "answered") return { text: "Answered", state: "done" };
  if (last?.kind === "refused") return { text: "Refused", state: "failed" };
  return { text: "No answer", state: "none" };
}

/** What one stage of the path says, for the request as it is and the step or letter open. */
export function stageStatus(id: string, view: RequestView | null, stage: Stage, follow: FollowMode | null): { text: string; state: StatusState } {
  const sent = Boolean(view?.sentOn);
  if (id === "ask") return sent || stage === "send" ? { text: "Done", state: "done" } : { text: "In progress", state: "progress" };
  if (id === "send") {
    if (sent && view?.sentOn) return { text: `Sent ${dayMonth(view.sentOn)}`, state: "done" };
    return stage === "send" ? { text: "In progress", state: "progress" } : { text: "Not yet", state: "none" };
  }
  if (!sent || !view) return { text: "Not yet", state: "none" };
  if (id === "wait") {
    if (view.follow.closed) return closedWait(view);
    if (view.status === "waiting-on-id") return { text: "Paused for ID", state: "waiting" };
    // The Wait step says what they did; the list row says late first (D-DR-064).
    if (view.status === "answered-in-part") return { text: "Answered in part", state: "waiting" };
    return rowStatus(view.status, view.deadline?.due ?? null, view.lateDays);
  }
  const closed = view.follow.closed;
  if (closed) return { text: `Closed ${dayMonth(closed.on)}`, state: closed.outcome === "done" ? "done" : "skipped" };
  if (follow) return { text: follow === "reminder" ? "Reminder" : "Complaint", state: "progress" };
  if (view.follow.complainedOn) return { text: "Complaint sent", state: "progress" };
  if (view.follow.remindedOn) return { text: "Reminder sent", state: "progress" };
  if (view.follow.canRemind) return { text: "Reminder offered", state: "none" };
  if (view.follow.canComplain) return { text: "Complaint offered", state: "none" };
  return { text: "If needed", state: "none" };
}

/**
 * Where a stage on the path leads when pressed: Wait, or the follow-up letter
 * a late request opens on. Null for a stage that cannot be opened, as before
 * sending or once closed (TEST-009).
 */
export function pathTarget(id: string, view: RequestView | null, today: string): FollowMode | "wait" | null {
  if (!view?.sentOn || view.follow.closed) return null;
  if (id === "wait") return "wait";
  if (id === "follow") return openingFollow(view, today) ?? (view.follow.canRemind ? "reminder" : view.follow.canComplain ? "complaint" : null);
  return null;
}

/** The stage the path marks as open: Follow up, Wait once sent, else the step before sending (TEST-009). */
export function openStage(stage: Stage, sent: boolean, atFollow: boolean): string {
  return atFollow ? "follow" : sent ? "wait" : stage === "letter" ? "ask" : stage;
}
