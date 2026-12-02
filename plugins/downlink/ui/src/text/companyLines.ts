import type { Contact, Handover, ListMatch, MyCompany } from "@freeorbit/plugin-client";

import { monthYear, shortDate } from "./dates.ts";
import { counted } from "@freeorbit/ui-kit/format";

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
  // One pass, each company sorted once, not looked up in the other lists (PERF-102).
  const matched: MyCompany[] = [];
  const needContact: MyCompany[] = [];
  const rest: MyCompany[] = [];
  for (const company of companies) {
    const fromUplink = company.origin === "uplink";
    const isMatched = fromUplink && company.matched;
    const noContact = fromUplink && !hasContact(company);
    if (isMatched) matched.push(company);
    if (noContact) needContact.push(company);
    if (!isMatched && !noContact) rest.push(company);
  }
  return { matched, needContact, rest };
}

/** A company from Uplink: its domains, then its contact or that the list has none. */
export function uplinkLine(company: MyCompany): string {
  const domains = company.domains.length ? company.domains.join(", ") : "No domain";
  return `${domains} · ${hasContact(company) ? contactLine(company.contact) : "not in the company list"}`;
}

/** "11 services arrived from Uplink", the first half of the hand-over line. */
export function arrivedTitle(handover: Handover): string {
  return `${counted(handover.sent, "service", "services")} arrived from Uplink`;
}

/** "4 Nov 2026 · names and domains only · 2 were already here". */
export function arrivedDetail(handover: Handover): string {
  const parts = [shortDate(handover.received), "names and domains only"];
  if (handover.already) parts.push(`${handover.already} ${handover.already === 1 ? "was" : "were"} already here`);
  // A service removed before is not added back (DR-05): what is neither added nor already here.
  const skipped = handover.sent - handover.added - handover.already;
  if (skipped > 0) parts.push(`${skipped} you removed before ${skipped === 1 ? "was" : "were"} left out`);
  return parts.join(" · ");
}

/** What saving a company says: already listed, matched to a list entry, or saved (DR-04). */
export function savedNote(name: string, existing: boolean, listed: string | null): string {
  if (existing) return `${name} is already on your list.`;
  if (listed) return `Saved ${name}. It is ${listed} in the list, so it uses that entry, with the contact you typed.`;
  return `Saved ${name}.`;
}

/** The add button under the search: "Add 3 companies", "Add 1 company", or "Add companies" with none picked. */
export function addLabel(picked: number): string {
  return picked === 0 ? "Add companies" : `Add ${counted(picked, "company", "companies")}`;
}
