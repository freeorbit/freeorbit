import type { RequestRow, Residence } from "@freeorbit/plugin-client";

import { dueSoon, lateRows, needsYou } from "./requests/rows.ts";

/** The block the overview suggests next, and the one request it points at (DR-01). */
export interface Suggestion {
  block: "prepare" | "ask" | "wait" | "follow";
  action: string;
  row: RequestRow | null;
}

/**
 * The one next step, the first of these that applies: say where you live, a
 * late request (the most late), the earliest due in seven days, a request not
 * sent, then picking another company (DR-01).
 */
export function suggest(residence: Residence | null, rows: RequestRow[], today: string): Suggestion {
  if (!residence) return { block: "prepare", action: "Say where you live", row: null };
  if (rows.length === 0) return { block: "prepare", action: "Pick companies", row: null };
  const late = lateRows(rows)[0];
  if (late) return { block: "follow", action: `Open ${late.company.name}`, row: late };
  const soon = dueSoon(rows, today)[0];
  if (soon) return { block: "wait", action: `Open ${soon.company.name}`, row: soon };
  const unsent = rows.find((row) => !row.sentOn);
  if (unsent) return { block: "ask", action: `Finish ${unsent.company.name}`, row: unsent };
  return { block: "prepare", action: "Pick another company", row: null };
}

/** The overview's blocks of requests: what is not sent, what waits, and what needs you (DR-01). */
export function blocks(rows: RequestRow[]) {
  const sent = rows.filter((row) => row.sentOn);
  const byDue = (a: RequestRow, b: RequestRow) => ((a.due ?? "9999") < (b.due ?? "9999") ? -1 : 1);
  return {
    ask: rows.filter((row) => !row.sentOn),
    wait: sent.filter((row) => !needsYou(row)).sort(byDue),
    follow: sent.filter(needsYou).sort((a, b) => (b.lateDays ?? 0) - (a.lateDays ?? 0)),
  };
}
