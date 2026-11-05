import type { FoundService, ListOrder } from "@freeorbit/plugin-client";

/** Groups the suggested order puts first. */
const PRIORITY = new Set(["finance", "government", "health"]);

/** A run of rows from one category, in list order. */
export interface RowGroup {
  id: string;
  label: string;
  rows: FoundService[];
}

/** The rows in list order: by group, then within it, with the name to break a tie. */
export function sortRows(rows: FoundService[]): FoundService[] {
  return [...rows].sort(
    (a, b) => a.groupPosition - b.groupPosition || a.position - b.position || a.name.localeCompare(b.name),
  );
}

/** Whether a row passes the category and status filters. */
export function matchesFilter(row: FoundService, category: string, status: string): boolean {
  return (category === "all" || row.categoryId === category) && (status === "all" || row.status === status);
}

/** Gather sorted rows into a group per run of one category. */
export function groupRows(rows: FoundService[]): RowGroup[] {
  const groups: RowGroup[] = [];
  for (const row of rows) {
    const last = groups[groups.length - 1];
    if (!last || last.id !== row.categoryId) {
      groups.push({ id: row.categoryId, label: row.category, rows: [row] });
    } else {
      last.rows.push(row);
    }
  }
  return groups;
}

/** The group marked "Suggested first". The user's own order has none. */
export function leadGroup(groups: RowGroup[], order: ListOrder): RowGroup | undefined {
  return order === "suggested" ? groups.find((group) => PRIORITY.has(group.id)) : undefined;
}

/** The service Next opens: the one after the open one, back to the first after the last, itself when it is alone (GM-18). */
export function nextRow(shown: FoundService[], at: number): FoundService | undefined {
  return shown.length > 0 ? shown[(at + 1) % shown.length] : undefined;
}
