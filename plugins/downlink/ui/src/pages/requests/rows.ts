import type { RequestRow } from "@freeorbit/plugin-client";
import type { StatusState } from "@freeorbit/ui-kit";

import { checksDue, closedStatus } from "./follow/followLines.ts";
import { daysBetween } from "./wait/dueLines.ts";
import { rowStatus } from "./wait/progressLines.ts";
import { counted } from "@freeorbit/ui-kit/format";

/** One row of the Requests list, as the list draws it. */
export interface ListRow {
  /** Stable while the page is open: the request, or the company with none. */
  key: string;
  row: RequestRow;
  detail: string;
  status: string;
  state: StatusState;
}

/** The list's groups, in the order the frames show them. */
export interface RowGroup {
  id: "follow" | "wait" | "ask" | "closed";
  label: string;
  rows: ListRow[];
}

/** The key a row keeps, so the open request stays open across a reload. */
export function rowKey(row: RequestRow): string {
  return row.request == null ? `company-${row.company.id}` : `request-${row.request}`;
}

/** A row's short status: the sent status, or how far the letter is (one rule for the list and the overview). */
export function shortStatus(row: RequestRow): { text: string; state: StatusState } {
  if (row.closed) return closedStatus(row);
  if (row.sentOn) return rowStatus(row.status, row.due, row.lateDays);
  // Not started and not sent are one status, Not sent (DR-03, D-DR-059).
  return { text: "Not sent", state: "none" };
}

function listRow(row: RequestRow): ListRow {
  const asked = row.asked.length ? row.asked.join(", ") : "Not started";
  const { text, state } = shortStatus(row);
  return { key: rowKey(row), row, detail: asked, status: text, state };
}

/** The rows of each open group, in list order: what needs you, what waits, what is not sent (DR-01). Closed rows are in none. */
export function splitRows(rows: RequestRow[]): { follow: RequestRow[]; wait: RequestRow[]; ask: RequestRow[] } {
  rows = rows.filter((row) => !row.closed);
  const sent = rows.filter((row) => row.sentOn);
  return {
    follow: sent.filter(needsYou),
    wait: sent.filter((row) => !needsYou(row)),
    ask: rows.filter((row) => !row.sentOn),
  };
}

/** Whether a sent request needs the user: late, answered, or refused (DR-01). */
export function needsYou(row: RequestRow): boolean {
  return (
    row.lateDays != null ||
    row.status === "answered-in-part" ||
    row.status === "answered-in-full" ||
    row.status === "refused"
  );
}

/** Which rows the list shows: the open ones, or the closed ones (DR-14). */
export type ListFilter = "open" | "closed";

/** Follow up for what needs you, Wait for the rest sent, Ask for what is not sent; or one Closed group. Empty groups are left out. */
export function groupRows(rows: RequestRow[], filter: ListFilter = "open"): RowGroup[] {
  if (filter === "closed") {
    const closed = rows.filter((row) => row.closed).sort((a, b) => (a.company.name < b.company.name ? -1 : 1));
    return closed.length ? [{ id: "closed", label: "Closed", rows: closed.map(listRow) }] : [];
  }
  const { follow, wait, ask } = splitRows(rows);
  return [
    { id: "follow" as const, label: "Follow up", rows: follow.map(listRow) },
    { id: "wait" as const, label: "Wait", rows: wait.map(listRow) },
    { id: "ask" as const, label: "Ask", rows: ask.map(listRow) },
  ].filter((group) => group.rows.length > 0);
}

/** Sent requests due within seven days and not late (DR-01). */
export function dueSoon(rows: RequestRow[], today: string): RequestRow[] {
  return rows
    .filter((row) => row.sentOn && !row.closed && row.due && row.lateDays == null && !needsYou(row) && row.status !== "waiting-on-id")
    .filter((row) => {
      const days = daysBetween(today, row.due ?? today);
      return days >= 0 && days <= 7;
    })
    .sort((a, b) => ((a.due ?? "") < (b.due ?? "") ? -1 : 1));
}

/** Late requests, the most late first (DR-01). */
export function lateRows(rows: RequestRow[]): RequestRow[] {
  return rows.filter((row) => row.lateDays != null).sort((a, b) => (b.lateDays ?? 0) - (a.lateDays ?? 0));
}

/** The header's count line, such as "1 late · 1 to follow up · 1 due in 7 days · 3 not sent · 1 check due". */
export function headerLine(rows: RequestRow[], today: string): string {
  const late = lateRows(rows).length;
  // Answered or refused, and not late: the user owes the next move (E2E-013).
  const follow = rows.filter((row) => !row.closed && row.lateDays == null && needsYou(row)).length;
  const soon = dueSoon(rows, today).length;
  const notSent = rows.filter((row) => !row.sentOn && !row.closed).length;
  const checks = checksDue(rows, today).length;
  const parts = [
    late ? `${late} late` : null,
    follow ? `${follow} to follow up` : null,
    soon ? `${soon} due in 7 days` : null,
    notSent ? `${notSent} not sent` : null,
    checks ? `${counted(checks, "check", "checks")} due` : null,
  ].filter(Boolean);
  return parts.join(" · ") || (rows.length ? "Nothing needs you" : "Nothing yet");
}

/** "1 company" or "14 companies". */
export function companiesLine(count: number): string {
  return counted(count, "company", "companies");
}
