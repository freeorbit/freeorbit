import { shortDate } from "@freeorbit/ui-kit/format";

/** "4 Nov 2026" from "2026-11-04", ui-kit's one short date. */
export { shortDate };

/** "4 Nov" from "2026-11-04", as a list row shows a date in the current year. */
export function dayMonth(date: string): string {
  return shortDate(date).split(" ").slice(0, 2).join(" ");
}

/** "Nov 2026" from "2026-11-05", as the list shows when an entry was checked. */
export function monthYear(date: string): string {
  return shortDate(date).split(" ").slice(1).join(" ");
}
