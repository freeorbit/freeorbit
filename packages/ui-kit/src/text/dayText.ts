/**
 * A day as the date field shows and reads it (decided 2026-11-08): shown as
 * `18 Oct 2026`, and read from that, from `2026-10-18`, or from `18/10/2026`,
 * always day first. Pure, so the rules have tests.
 */

import { shortDate } from "./format.ts";

const MONTHS = ["jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec"];

/** `YYYY-MM-DD` for a real day, or null. */
export function isoDay(year: number, month: number, day: number): string | null {
  if (!Number.isInteger(year) || year < 1000 || year > 9999) return null;
  const at = new Date(Date.UTC(year, month - 1, day));
  if (at.getUTCFullYear() !== year || at.getUTCMonth() !== month - 1 || at.getUTCDate() !== day) return null;
  return `${year}-${String(month).padStart(2, "0")}-${String(day).padStart(2, "0")}`;
}

/** The day a person typed, as `YYYY-MM-DD`, or null when it is not one. */
export function readDay(text: string): string | null {
  const words = text.trim().toLowerCase().replace(/,/g, " ");
  let match = words.match(/^(\d{4})-(\d{1,2})-(\d{1,2})$/);
  if (match) return isoDay(Number(match[1]), Number(match[2]), Number(match[3]));
  match = words.match(/^(\d{1,2})[/.](\d{1,2})[/.](\d{4})$/);
  if (match) return isoDay(Number(match[3]), Number(match[2]), Number(match[1]));
  match = words.match(/^(\d{1,2})\s+([a-z]{3,})\.?\s+(\d{4})$/);
  if (match) {
    const word = match[2] ?? "";
    const month = MONTHS.findIndex((name) => word.startsWith(name));
    if (month === -1) return null;
    return isoDay(Number(match[3]), month + 1, Number(match[1]));
  }
  return null;
}

/** How the field shows a `YYYY-MM-DD` day: `18 Oct 2026`. */
export function showDay(day: string): string {
  return day ? shortDate(day) : "";
}

/** The weeks of a month for the calendar, Monday first: each a list of seven days or nulls. */
export function monthWeeks(year: number, month: number): (string | null)[][] {
  const first = new Date(Date.UTC(year, month - 1, 1)).getUTCDay();
  const lead = (first + 6) % 7;
  const length = new Date(Date.UTC(year, month, 0)).getUTCDate();
  const cells: (string | null)[] = Array.from({ length: lead }, () => null);
  for (let day = 1; day <= length; day++) cells.push(isoDay(year, month, day));
  while (cells.length % 7) cells.push(null);
  const weeks = [];
  for (let i = 0; i < cells.length; i += 7) weeks.push(cells.slice(i, i + 7));
  return weeks;
}
