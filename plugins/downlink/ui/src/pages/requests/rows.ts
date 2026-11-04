import type { RequestRow } from "@freeorbit/plugin-client";
import type { StatusState } from "@freeorbit/ui-kit";

import { shortDate } from "../companyLines.ts";

/** One row of the Requests list, as the list draws it. */
export interface ListRow {
  /** Stable while the page is open: the request, or the company with none. */
  key: string;
  row: RequestRow;
  detail: string;
  status: string;
  state: StatusState;
}

/** The list's groups, in the order the frames show them. Follow up comes with chunk 31. */
export interface RowGroup {
  id: "wait" | "ask";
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
    const status = row.due ? `Due ${shortDate(row.due)}` : `Sent ${shortDate(row.sentOn)}`;
    return { key: rowKey(row), row, detail: asked, status, state: "progress" };
  }
  if (row.request != null && row.letterReady) {
    return { key: rowKey(row), row, detail: asked, status: "Letter ready", state: "waiting" };
  }
  return { key: rowKey(row), row, detail: asked, status: "Not sent", state: "none" };
}

/** Requests in Wait once sent, the rest in Ask. Empty groups are left out (DR-06, DR-08). */
export function groupRows(rows: RequestRow[]): RowGroup[] {
  const wait = rows.filter((row) => row.sentOn).map(listRow);
  const ask = rows.filter((row) => !row.sentOn).map(listRow);
  return [
    { id: "wait" as const, label: "Wait", rows: wait },
    { id: "ask" as const, label: "Ask", rows: ask },
  ].filter((group) => group.rows.length > 0);
}

/** The header's count line, such as "3 not sent · 2 sent". */
export function headerLine(rows: RequestRow[]): string {
  const sent = rows.filter((row) => row.sentOn).length;
  const notSent = rows.length - sent;
  return [notSent ? `${notSent} not sent` : null, sent ? `${sent} sent` : null].filter(Boolean).join(" · ") || "Nothing yet";
}

/** "1 company" or "14 companies". */
export function companiesLine(count: number): string {
  return count === 1 ? "1 company" : `${count} companies`;
}
