import type { RequestRow, Residence } from "@freeorbit/plugin-client";
import type { OverviewStep, StatusState } from "@freeorbit/ui-kit";

import { checksDue, followAction, followStep } from "../requests/follow/followLines.ts";
import { lateRows, shortStatus, splitRows } from "../requests/rows.ts";

/** The block the overview suggests next, and the one request it points at (DR-01). */
export interface Suggestion {
  block: "prepare" | "ask" | "wait" | "follow";
  action: string;
  row: RequestRow | null;
}

/**
 * The one next step, the first of these that applies: say where you live, a
 * late request (the most late), a due erasure check, the earliest due however far off, a request not
 * sent, then picking another company (DR-01). A late request's button names
 * its follow-up: the reminder, or the complaint after the law's wait (DR-12, DR-13).
 */
export function suggest(residence: Residence | null, rows: RequestRow[], today: string): Suggestion {
  if (!residence) return { block: "prepare", action: "Say where you live", row: null };
  if (rows.length === 0) return { block: "prepare", action: "Pick companies", row: null };
  const late = lateRows(rows)[0];
  if (late) return { block: "follow", action: followAction(late, today), row: late };
  // A due erasure check comes after late requests, until the new request is made or the check dropped (DR-01, DR-15).
  const check = checksDue(rows, today)[0];
  if (check) return { block: "follow", action: `Check ${check.company.name}`, row: check };
  // "Then the earliest due" (DR-01), however far off. The seven days belong only to the Late and due soon list.
  const due = blocks(rows).wait.find((row) => row.due);
  if (due) return { block: "wait", action: `Open ${due.company.name}`, row: due };
  const unsent = rows.find((row) => !row.sentOn);
  if (unsent) return { block: "ask", action: `Finish ${unsent.company.name}`, row: unsent };
  return { block: "prepare", action: "Pick another company", row: null };
}

/** The overview's blocks of requests: what is not sent, what waits, and what needs you (DR-01). */
export function blocks(rows: RequestRow[]) {
  // The list's own groups, sorted for the overview: the soonest due, the most late.
  const { follow, wait, ask } = splitRows(rows);
  const byDue = (a: RequestRow, b: RequestRow) => ((a.due ?? "9999") < (b.due ?? "9999") ? -1 : 1);
  return {
    ask,
    wait: [...wait].sort(byDue),
    follow: [...follow].sort((a, b) => (b.lateDays ?? 0) - (a.lateDays ?? 0)),
  };
}

/** Up to three of a block's requests, as its step lines, in the list's own words. */
export function blockSteps(rows: RequestRow[]): OverviewStep[] {
  return rows.slice(0, 3).map((row) => {
    const { text, state } = shortStatus(row);
    return { label: row.company.name, status: text, state };
  });
}

/** Follow up's step lines: what each request needs next, such as "Late. Send a reminder." (dr-overview). */
export function followSteps(rows: RequestRow[], today: string): OverviewStep[] {
  return rows.slice(0, 3).map((row) => {
    const { text, state } = followStep(row, today, shortStatus(row));
    return { label: row.company.name, status: text, state };
  });
}

/** "2 more due later", on the frame line of a block with more than three. */
export function more(rows: RequestRow[], words: string): string | undefined {
  return rows.length > 3 ? `${rows.length - 3} more ${words}` : undefined;
}

/** Rows Late and due soon shows; the rest are a "more" line that opens Requests. */
const SOON_SHOWN = 5;

/** The rows Late and due soon shows, and the line for the rest, if any. */
export function soonShown(rows: RequestRow[]): { shown: RequestRow[]; rest?: string } {
  const rest = rows.length - SOON_SHOWN;
  return { shown: rows.slice(0, SOON_SHOWN), rest: rest > 0 ? `${rest} more in Requests` : undefined };
}

/** Each block's status on its frame line (DR-01). */
export function blockStatuses(
  residence: Residence | null,
  rows: RequestRow[],
): Record<"prepare" | "ask" | "wait" | "follow", { text: string; state: StatusState }> {
  const { ask, wait, follow } = blocks(rows);
  const none = { text: "Not started", state: "none" as const };
  return {
    prepare: residence && rows.length ? { text: "Done", state: "done" } : residence ? { text: "In progress", state: "progress" } : none,
    ask: rows.length === 0 ? none : ask.length ? { text: `${ask.length} not sent`, state: "progress" } : { text: "All sent", state: "done" },
    wait: wait.length ? { text: `${wait.length} waiting`, state: "progress" } : none,
    follow: follow.length ? { text: `${follow.length} need you`, state: "waiting" } : none,
  };
}
