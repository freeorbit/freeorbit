import type { RequestRow } from "@freeorbit/plugin-client";
import type { StatusState } from "@freeorbit/ui-kit";

import { rowStatus } from "./progressLines.ts";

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
  id: "follow" | "wait" | "ask";
  label: string;
  rows: ListRow[];
}

/** The key a row keeps, so the open request stays open across a reload. */
export function rowKey(row: RequestRow): string {
  return row.request == null ? `company-${row.company.id}` : `request-${row.request}`;
}

function listRow(row: RequestRow): ListRow {
  const asked = row.asked.length ? row.asked.join(", ") : "Not started";
  if (row.sentOn) {
    const { text, state } = rowStatus(row.status, row.due, row.lateDays);
    return { key: rowKey(row), row, detail: asked, status: text, state };
  }
  if (row.request != null && row.letterReady) {
    return { key: rowKey(row), row, detail: asked, status: "Letter ready", state: "waiting" };
  }
  return { key: rowKey(row), row, detail: asked, status: "Not sent", state: "none" };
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

/** Follow up for what needs you, Wait for the rest sent, Ask for what is not sent. Empty groups are left out. */
export function groupRows(rows: RequestRow[]): RowGroup[] {
  const sent = rows.filter((row) => row.sentOn);
  const follow = sent.filter(needsYou).map(listRow);
  const wait = sent.filter((row) => !needsYou(row)).map(listRow);
  const ask = rows.filter((row) => !row.sentOn).map(listRow);
  return [
    { id: "follow" as const, label: "Follow up", rows: follow },
    { id: "wait" as const, label: "Wait", rows: wait },
    { id: "ask" as const, label: "Ask", rows: ask },
  ].filter((group) => group.rows.length > 0);
}

/** Days until a date, from today. */
function daysUntil(date: string, today: string): number {
  return Math.round((Date.parse(`${date}T00:00:00Z`) - Date.parse(`${today}T00:00:00Z`)) / 86_400_000);
}

/** Sent requests due within seven days and not late (DR-01). */
export function dueSoon(rows: RequestRow[], today: string): RequestRow[] {
  return rows
    .filter((row) => row.sentOn && row.due && row.lateDays == null && !needsYou(row) && row.status !== "waiting-on-id")
    .filter((row) => {
      const days = daysUntil(row.due ?? today, today);
      return days >= 0 && days <= 7;
    })
    .sort((a, b) => ((a.due ?? "") < (b.due ?? "") ? -1 : 1));
}

/** Late requests, the most late first (DR-01). */
export function lateRows(rows: RequestRow[]): RequestRow[] {
  return rows.filter((row) => row.lateDays != null).sort((a, b) => (b.lateDays ?? 0) - (a.lateDays ?? 0));
}

/** The header's count line, such as "1 late · 1 due in 7 days · 3 not sent". */
export function headerLine(rows: RequestRow[], today: string): string {
  const late = lateRows(rows).length;
  const soon = dueSoon(rows, today).length;
  const notSent = rows.filter((row) => !row.sentOn).length;
  const parts = [
    late ? `${late} late` : null,
    soon ? `${soon} due in 7 days` : null,
    notSent ? `${notSent} not sent` : null,
  ].filter(Boolean);
  return parts.join(" · ") || (rows.length ? "Nothing needs you" : "Nothing yet");
}

/** "1 company" or "14 companies". */
export function companiesLine(count: number): string {
  return count === 1 ? "1 company" : `${count} companies`;
}
