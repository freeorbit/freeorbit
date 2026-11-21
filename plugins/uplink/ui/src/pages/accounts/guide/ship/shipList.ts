import type { ShipChange, ShipPreview, ShipRow } from "@freeorbit/plugin-client/dev-bindings";
import { joinAnd, shortDate } from "@freeorbit/ui-kit/format";

// The Shipping list's words and order (gm-guides-shiplist, GM-41.14 to
// GM-41.22). Loaded only in a developer build (D-GM-136).

/** What a write does to the file, as the list and preview name it (D-GM-157). */
export function changeLabel(change: ShipChange): string {
  return change === "new" ? "New file" : change === "changed" ? "Changed" : "Date only";
}

/** Where the row's guides came from (D-GM-162). */
function sourceWords(preview: ShipPreview): string {
  const from =
    preview.source === "run" ? "Guides run" : preview.source === "panel" ? "Side panel" : "Guides run and side panel";
  return preview.edited ? `${from}, edited since` : from;
}

/** The row's second line: its tasks, where the guides came from, and what stays here. */
export function rowLine(row: ShipRow): string {
  const parts = [row.tasks.join(", ")];
  if (row.preview) {
    parts.push(sourceWords(row.preview));
    if (row.preview.change === "new") parts.push("not in our catalog");
    if (row.preview.leftOut.length > 0) parts.push(`${joinAnd(row.preview.leftOut)} stays here`);
  }
  return parts.join(" · ");
}

/** The checked date, or for a side-panel guide the day it was saved (D-GM-160). */
export function dayLabel(preview: ShipPreview): string {
  return `${preview.source === "panel" ? "Saved" : "Checked"} ${shortDate(preview.checked)}`;
}

/** The rows the list shows: date-only ones only once asked for (D-GM-158). */
export function shownRows(rows: ShipRow[], showMatching: boolean): ShipRow[] {
  return rows.filter((row) => showMatching || row.preview?.change !== "date-only");
}

/** How many rows still match our guides, left out until asked for. */
export function matchingCount(rows: ShipRow[]): number {
  return rows.filter((row) => row.preview?.change === "date-only").length;
}

/** The rows ticked when the list opens: every one that can be written, but date only. */
export function firstTicks(rows: ShipRow[]): Set<string> {
  return new Set(rows.filter((row) => row.preview && row.preview.change !== "date-only").map((row) => row.organization));
}

/** The status a file's change shows with (MOD-276). */
export function changeState(change: ShipChange): "done" | "waiting" {
  return change === "new" ? "done" : "waiting";
}

/** The folder a preview's file is written to, from its path (MOD-275). */
export function folderOf(path: string): string {
  return path.slice(0, path.lastIndexOf("/"));
}
