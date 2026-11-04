import type { Contact, ListMatch, MyCompany } from "@freeorbit/plugin-client";

const MONTHS = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

/** "4 Nov" from "2026-11-04", as a list row shows a date. */
export function shortDate(date: string): string {
  const [, month, day] = date.split("-");
  return `${Number(day)} ${MONTHS[Number(month) - 1] ?? month}`;
}

/** "4 Nov 2026" from "2026-11-04". */
export function mediumDate(date: string): string {
  return `${shortDate(date)} ${date.slice(0, 4)}`;
}

/** "Nov 2026" from "2026-11-05", as the list shows when an entry was checked. */
export function monthYear(date: string): string {
  const [year, month] = date.split("-");
  return `${MONTHS[Number(month) - 1] ?? month} ${year}`;
}

/** The ways to reach a company, in one short line (DR-03). */
export function contactLine(contact: Contact): string {
  const ways = [contact.email, contact.form ? "web form" : null].filter(Boolean) as string[];
  if (ways.length) return ways.join(" · ");
  return contact.postal ? `Post only: ${contact.postal.replace(/\s*\n\s*/g, ", ")}` : "No contact yet";
}

/** A search result's detail line: contact, check date, and the reach note when the list knows. */
export function matchLine(match: ListMatch): string {
  const parts = [contactLine(match.contact), `checked ${monthYear(match.checked)}`];
  if (match.mayNotReach) parts.push("The law may not reach this company: the list names no country this version covers.");
  return parts.join(" · ");
}

/** A company on the user's list: contact, then where it came from. */
export function mineLine(company: MyCompany): string {
  const from =
    company.origin === "own"
      ? "added by you"
      : company.origin === "uplink"
        ? "from Uplink"
        : `from the list${company.checked ? `, checked ${monthYear(company.checked)}` : ""}`;
  return `${contactLine(company.contact)} · ${from}`;
}

/** The count line above the list, such as "14 on your list · 1 added by you". */
export function countLine(companies: MyCompany[]): string {
  const own = companies.filter((company) => company.origin === "own").length;
  const parts = [`${companies.length} on your list`];
  if (own) parts.push(`${own} added by you`);
  return parts.join(" · ");
}
