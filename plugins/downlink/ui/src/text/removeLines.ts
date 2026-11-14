import type { DownlinkRemoval } from "@freeorbit/plugin-client";

import { dayMonth } from "./dates.ts";

/** What the remove dialog says, as in dr-confirm-remove (DR-04, DR-17). */
export interface RemoveLines {
  title: string;
  /** What goes, and that earlier backups keep it (decided 2026-11-05). */
  body: string;
  /** That nothing is unsent or contacted, and the way to keep a record. */
  note: string;
  /** Export first is offered when there is a request to export. */
  canExport: boolean;
}

const BACKUPS = "Backups made before today still hold them.";

/** The remove dialog's title and lines: what goes, what stays, and what a sent letter still means (DR-17). */
export function removeLines(removal: DownlinkRemoval): RemoveLines {
  const { company, companyGoes, requests, sent } = removal;
  const check = removal.checkOn ? `, and the check on ${dayMonth(removal.checkOn)}` : "";
  const letters = requests > 1 ? "Their letters, dates" : sent > 0 ? "The letter as sent, its dates" : "The letter, its dates";
  const contact = sent > 0 ? `A letter you already sent is not unsent, and this does not contact ${company}.` : `This does not contact ${company}.`;
  if (companyGoes && requests === 0) {
    return {
      title: `Remove ${company}?`,
      body: `${company} comes off your list. Its contact and your details for it are deleted from Freeorbit. ${BACKUPS}`,
      note: contact,
      canExport: false,
    };
  }
  const note = `${contact} To keep a record, export it first.`;
  if (companyGoes) {
    const which = requests === 1 ? "its one request" : `its ${requests} requests`;
    return {
      title: `Remove ${company}?`,
      body: `${company} comes off your list with ${which}. ${letters}, your details for it, your notes${check} are deleted from Freeorbit. ${BACKUPS}`,
      note,
      canExport: true,
    };
  }
  return {
    title: `Remove this request to ${company}?`,
    body: `${letters}, your notes${check} are deleted from Freeorbit. ${company} stays on your list, with its details for a later letter. ${BACKUPS}`,
    note,
    canExport: true,
  };
}
