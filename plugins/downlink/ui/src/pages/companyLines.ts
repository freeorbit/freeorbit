import type { Contact, Handover, ListMatch, MyCompany } from "@freeorbit/plugin-client";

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

/** Whether a company has any way to reach it. */
export function hasContact(company: MyCompany): boolean {
  return Boolean(company.contact.email || company.contact.form || company.contact.postal);
}

/** The companies from Uplink, split as the page shows them (DR-05). */
export function uplinkGroups(companies: MyCompany[]): {
  matched: MyCompany[];
  needContact: MyCompany[];
  rest: MyCompany[];
} {
  const fromUplink = (company: MyCompany) => company.origin === "uplink";
  const matched = companies.filter((company) => fromUplink(company) && company.matched);
  const needContact = companies.filter((company) => fromUplink(company) && !hasContact(company));
  const rest = companies.filter((company) => !matched.includes(company) && !needContact.includes(company));
  return { matched, needContact, rest };
}

/** A company from Uplink: its domains, then its contact or that the list has none. */
export function uplinkLine(company: MyCompany): string {
  const domains = company.domains.length ? company.domains.join(", ") : "No domain";
  return `${domains} · ${hasContact(company) ? contactLine(company.contact) : "not in the company list"}`;
}

/** "11 services arrived from Uplink", the first half of the hand-over line. */
export function arrivedTitle(handover: Handover): string {
  return `${handover.sent} ${handover.sent === 1 ? "service" : "services"} arrived from Uplink`;
}

/** "4 Nov 2026 · names and domains only · 2 were already here". */
export function arrivedDetail(handover: Handover): string {
  const parts = [mediumDate(handover.received), "names and domains only"];
  if (handover.already) parts.push(`${handover.already} ${handover.already === 1 ? "was" : "were"} already here`);
  return parts.join(" · ");
}
