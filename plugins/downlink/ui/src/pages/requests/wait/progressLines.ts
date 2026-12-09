import type { AnswerCount, Event, RequestView, Status } from "@freeorbit/plugin-client";
import type { StatusState } from "@freeorbit/ui-kit";

import { dayMonth, shortDate } from "../../../text/dates.ts";
import { daysBetween, wayWords } from "./dueLines.ts";
import { counted } from "@freeorbit/ui-kit/format";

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
  closed: "Closed",
};

/** "Late 6 days", or "Late 1 day". */
export function lateLine(days: number): string {
  return `Late ${counted(days, "day", "days")}`;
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
      return { text: due ? `Extended to ${dayMonth(due)}` : "Extended", state: "progress" };
    default:
      return { text: due ? `Due ${dayMonth(due)}` : "Sent", state: "progress" };
  }
}

/** One thing that happened, in the timeline's words. Full or in part is the backend's count (UI-009). */
export function eventLine(event: Event, answers: AnswerCount[]): string {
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
      return `Claimed more time${event.value ? `, to ${shortDate(event.value)}` : ""}.${note}`;
    case "answered": {
      const count = answers.find((answer) => answer.event === event.id);
      return `${!count || count.full ? "Answered in full" : `Answered in part: ${count.came} of ${count.of}`}.${note}`;
    }
    case "refused":
      return `Refused${event.value ? `: "${event.value}"` : ""}.${note}`;
    case "reminder-sent":
      return `Reminder sent.${note}`;
    case "complaint-sent":
      return `Complaint sent to the regulator.${event.value ? ` Reference ${event.value}.` : ""}${note}`;
    case "regulator-replied":
      return `The regulator replied.${note}`;
    case "closed":
      return `${event.value === "given-up" ? "Closed: given up" : "Closed as done"}.${note}`;
    case "reopened":
      return `Reopened.${note}`;
    case "undone":
      return `Undid: ${undoneWords(event.letter)}.`;
  }
}

/** What an undo took back, from the kind it stored, such as "reminder-sent" (DR-10). */
function undoneWords(kind: string | null | undefined): string {
  const words: Record<string, string> = {
    acknowledged: "acknowledged",
    "id-asked": "asked for my ID",
    "proof-sent": "proof sent",
    "id-reply-sent": "the reply about proof",
    extended: "more time claimed",
    answered: "the answer",
    refused: "refused",
    "reminder-sent": "reminder sent",
    "complaint-sent": "complaint sent",
    "regulator-replied": "the regulator's reply",
  };
  return (kind && words[kind]) || "a change";
}

/** A dot on the timeline. */
export interface TimelineItem {
  when: string | null;
  what: string;
}

/** What happened, in date order, starting with the letter itself (DR-10). */
export function timeline(view: RequestView): TimelineItem[] {
  const way = wayWords(view.sentBy);
  // Once they ask for proof, the first due date is no longer the deadline (E2E-012).
  const asked = view.events.some((event) => event.kind === "id-asked");
  const first = view.deadline ? dayMonth(view.deadline.firstDue) : null;
  const due = !first
    ? ""
    : !asked
      ? ` Due ${first}.`
      : ` Was due ${first}${view.status === "waiting-on-id" ? ", paused" : ""}.`;
  const items: TimelineItem[] = view.sentOn ? [{ when: dayMonth(view.sentOn), what: `Sent ${way}.${due}` }] : [];
  const events = [...view.events].sort((a, b) => (a.on === b.on ? a.id - b.id : a.on < b.on ? -1 : 1));
  for (const event of events) items.push({ when: dayMonth(event.on), what: eventLine(event, view.answers) });
  return items;
}

/** The hollow dot: what comes next, and whether it is late (decided 2026-11-05). */
export function nextStep(view: RequestView, today: string): { what: string; late: boolean } {
  const due = view.deadline?.due ?? null;
  const follow = view.follow;
  if (follow.closed) {
    return { what: follow.checkOn ? `Next: check again on ${shortDate(follow.checkOn)}` : "Closed. Nothing comes next.", late: false };
  }
  if (follow.complainedOn) return { what: "Next: wait for the regulator, which may take months", late: false };
  if (follow.remindedOn && follow.complainFrom) {
    return daysBetween(today, follow.complainFrom) > 0
      ? { what: `Next: if nothing comes by ${shortDate(follow.complainFrom)}, complain`, late: Boolean(view.lateDays) }
      : { what: "Next: the wait after the reminder is over, so complain", late: Boolean(view.lateDays) };
  }
  // A part answer says what is missing and what to do, late or not (D-DR-064); its
  // list row still says how late (E2E-004).
  if (view.lateDays && view.status !== "answered-in-part") {
    return { what: `${lateLine(view.lateDays)} · no answer since ${shortDate(due ?? today)}`, late: true };
  }
  switch (view.status) {
    case "waiting-on-id":
      return { what: "Next: paused until you send proof", late: false };
    case "answered-in-part": {
      const missing = missingCount(view);
      return { what: `Next: ask for the ${counted(missing, "missing thing", "missing things")}, or complain`, late: Boolean(view.lateDays) };
    }
    case "refused":
      return { what: "Next: you can complain to the regulator", late: false };
    case "answered-in-full":
      return { what: "Next: close the request when you have what you need", late: false };
    default:
      if (!due) return { what: "Next: no due date is worked out for a request by hand", late: false };
      return { what: `Next: answer due ${dayMonth(due)} · ${daysLeftLine(due, today)}`, late: false };
  }
}

/** "14 days left", "1 day left", or "due today". */
export function daysLeftLine(due: string, today: string): string {
  const days = daysBetween(today, due);
  if (days <= 0) return "due today";
  return `${counted(days, "day", "days")} left`;
}

/** "In 5 days", for a request due soon on the overview (dr-overview). */
export function inDaysLine(due: string, today: string): string {
  const days = daysBetween(today, due);
  if (days <= 0) return "Due today";
  return `In ${counted(days, "day", "days")}`;
}

/** How many things of a full answer did not come, from the last answer by date (MOD-060). */
export function missingCount(view: RequestView): number {
  return view.lastAnswer?.missing ?? 0;
}
