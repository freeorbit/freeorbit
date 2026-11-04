import type { Event, RequestView, Status } from "@freeorbit/plugin-client";
import type { StatusState } from "@freeorbit/ui-kit";

import { mediumDate, shortDate } from "../companyLines.ts";

/** A status in the words the page uses (DR-10). Late is shown, never chosen. */
export const STATUS_LABEL: Record<Status, string> = {
  "not-sent": "Not sent",
  sent: "Sent",
  acknowledged: "Acknowledged",
  "waiting-on-id": "Waiting on your ID",
  extended: "Extended",
  "answered-in-full": "Answered in full",
  "answered-in-part": "Answered in part",
  refused: "Refused",
};

/** "Late 6 days", or "Late 1 day". */
export function lateLine(days: number): string {
  return `Late ${days} ${days === 1 ? "day" : "days"}`;
}

/** The short status a list row or the Wait stage shows, and its color. */
export function rowStatus(
  status: Status,
  due: string | null | undefined,
  late: number | null | undefined,
): { text: string; state: StatusState } {
  if (late) return { text: lateLine(late), state: "waiting" };
  switch (status) {
    case "waiting-on-id":
      return { text: "Waiting on your ID", state: "waiting" };
    case "answered-in-part":
      return { text: "Answered in part", state: "waiting" };
    case "refused":
      return { text: "Refused", state: "failed" };
    case "answered-in-full":
      return { text: "Answered in full", state: "done" };
    case "extended":
      return { text: due ? `Extended to ${shortDate(due)}` : "Extended", state: "progress" };
    default:
      return { text: due ? `Due ${shortDate(due)}` : "Sent", state: "progress" };
  }
}

/** One thing that happened, in the timeline's words. */
export function eventLine(event: Event, items: string[]): string {
  const note = event.note.trim() ? ` "${event.note.trim()}"` : "";
  switch (event.kind) {
    case "acknowledged":
      return `Acknowledged.${event.value ? ` Reference ${event.value}.` : ""}${note}`;
    case "id-asked":
      return `Asked for my ID.${note}`;
    case "proof-sent":
      return `Proof sent. The deadline started again.${note}`;
    case "id-reply-sent":
      return `Replied that the proof asked for is too much.${note}`;
    case "extended":
      return `Claimed more time${event.value ? `, to ${mediumDate(event.value)}` : ""}.${note}`;
    case "answered": {
      const ticked = (event.value ?? "").split(",").filter(Boolean).length;
      const full = ticked >= items.length;
      return `${full ? "Answered in full" : `Answered in part: ${ticked} of ${items.length}`}.${note}`;
    }
    case "refused":
      return `Refused${event.value ? `: "${event.value}"` : ""}.${note}`;
  }
}

/** A dot on the timeline. */
export interface TimelineItem {
  when: string | null;
  what: string;
}

/** What happened, in date order, starting with the letter itself (DR-10). */
export function timeline(view: RequestView): TimelineItem[] {
  const way = view.sentBy === "post" ? "by post" : view.sentBy === "form" ? "through the web form" : "by email";
  const due = view.deadline ? ` Due ${shortDate(view.deadline.firstDue)}.` : "";
  const items: TimelineItem[] = view.sentOn ? [{ when: shortDate(view.sentOn), what: `Sent ${way}.${due}` }] : [];
  const events = [...view.events].sort((a, b) => (a.on === b.on ? a.id - b.id : a.on < b.on ? -1 : 1));
  for (const event of events) items.push({ when: shortDate(event.on), what: eventLine(event, view.answerItems) });
  return items;
}

/** The hollow dot: what comes next, and whether it is late (decided 2026-11-05). */
export function nextStep(view: RequestView, today: string): { what: string; late: boolean } {
  const due = view.deadline?.due ?? null;
  if (view.lateDays) return { what: `${lateLine(view.lateDays)} · no answer since ${mediumDate(due ?? today)}`, late: true };
  switch (view.status) {
    case "waiting-on-id":
      return { what: "Next: paused until you send proof", late: false };
    case "answered-in-part": {
      const missing = missingCount(view);
      return { what: `Next: ask for the ${missing} missing ${missing === 1 ? "thing" : "things"}, or complain`, late: false };
    }
    case "refused":
      return { what: "Next: you can complain to the regulator", late: false };
    case "answered-in-full":
      return { what: "Next: close the request when you have what you need", late: false };
    default:
      if (!due) return { what: "Next: no due date is worked out for a request by hand", late: false };
      return { what: `Next: answer due ${shortDate(due)} · ${daysLeftLine(due, today)}`, late: false };
  }
}

/** "14 days left", "1 day left", or "due today". */
export function daysLeftLine(due: string, today: string): string {
  const days = Math.round((Date.parse(`${due}T00:00:00Z`) - Date.parse(`${today}T00:00:00Z`)) / 86_400_000);
  if (days <= 0) return "due today";
  return `${days} ${days === 1 ? "day" : "days"} left`;
}

/** "In 5 days", for a request due soon on the overview (dr-overview). */
export function inDaysLine(due: string, today: string): string {
  const days = Math.round((Date.parse(`${due}T00:00:00Z`) - Date.parse(`${today}T00:00:00Z`)) / 86_400_000);
  if (days <= 0) return "Due today";
  return `In ${days} ${days === 1 ? "day" : "days"}`;
}

/** How many things of a full answer did not come, from the last answer's ticks. */
export function missingCount(view: RequestView): number {
  const answer = [...view.events].reverse().find((event) => event.kind === "answered");
  const ticked = (answer?.value ?? "").split(",").filter(Boolean).length;
  return Math.max(0, view.answerItems.length - ticked);
}
