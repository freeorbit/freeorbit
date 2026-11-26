import type { CategoryOption, FoundService, ListOrder } from "@freeorbit/plugin-client";

/** Groups the suggested order puts first. */

/** A run of rows from one category, in list order. */
export interface ServiceGroup {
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

/** Whether a row's name or one of its domains holds the search, ignoring case and spaces at the ends (D-GM-145). An empty search matches every row. */
export function matchesSearch(row: FoundService, search: string): boolean {
  const needle = search.trim().toLocaleLowerCase();
  if (needle === "") return true;
  return row.name.toLocaleLowerCase().includes(needle) || row.domains.some((domain) => domain.toLocaleLowerCase().includes(needle));
}

/** The rows the list shows, and how many more the search finds that the category and status filters hide (D-GM-147). */
export function filterRows(rows: FoundService[], search: string, category: string, status: string): { shown: FoundService[]; hiddenMatches: number } {
  const found = rows.filter((row) => matchesSearch(row, search));
  const shown = found.filter((row) => matchesFilter(row, category, status));
  return { shown, hiddenMatches: found.length - shown.length };
}

/** Gather sorted rows into a group per run of one category. */
export function groupRows(rows: FoundService[]): ServiceGroup[] {
  const groups: ServiceGroup[] = [];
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
export function leadGroup(groups: ServiceGroup[], order: ListOrder, categories: CategoryOption[]): ServiceGroup | undefined {
  // The backend says which categories lead (MOD-329), so the two never disagree.
  const leads = new Set(categories.filter((category) => category.leads).map((category) => category.id));
  return order === "suggested" ? groups.find((group) => leads.has(group.id)) : undefined;
}

/** The service Next opens: the one after the open one, back to the first after the last, itself when it is alone (GM-18). */
export function nextRow(shown: FoundService[], at: number): FoundService | undefined {
  return shown.length > 0 ? shown[(at + 1) % shown.length] : undefined;
}
