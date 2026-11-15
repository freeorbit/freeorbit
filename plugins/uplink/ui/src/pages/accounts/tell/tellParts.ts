import type { Person, Tell } from "@freeorbit/plugin-client";

import { stillToTell } from "./tellStatus.ts";

/** Says what a draft uses and where it goes, as the panel does for a question (GM-30). */
export function draftLine(onThisComputer: boolean, server: string | null, encrypted: boolean): string {
  if (onThisComputer) return "A draft uses only your two addresses and this message, and runs on this computer.";
  return `A draft sends only your two addresses and this message to ${server}${encrypted ? "" : ", not encrypted"}.`;
}

/** The people whose name or address holds the search text. */
export function searchPeople(people: Person[], search: string): Person[] {
  const want = search.trim().toLowerCase();
  if (!want) return people;
  return people.filter((p) => p.name.toLowerCase().includes(want) || (p.email ?? "").toLowerCase().includes(want));
}

/** Who can be told, who is picked, and who of those is still waiting. */
export function tellPeople(tell: Tell) {
  const withEmail = tell.people.filter((p) => p.email);
  const picked = withEmail.filter((p) => p.picked);
  return {
    withEmail,
    picked,
    pending: picked.filter(stillToTell),
    noEmail: tell.people.length - withEmail.length,
  };
}

/** The help line, which says how the message leaves: from here, or from the provider's site. */
export function tellHelp(guided: boolean, site: string, from: string): string {
  return guided
    ? `This app cannot send from ${site}. Pick who to tell and edit the message, then copy both into a new message at ${site} and send it there. Nothing is sent from here.`
    : `Pick who to tell, and edit the message. This app sends one message to each person from ${from}, and only after you confirm. You can tell nobody and still finish.`;
}

/** Why the message cannot be sent as typed, as the backend refuses it (GM-20.8, GM-20.9). */
export function messageRefused(subject: string, body: string): string | null {
  const noSubject = subject.trim() === "";
  const noBody = body.trim() === "";
  if (noSubject && noBody) return "Write a subject and a message before sending.";
  if (noSubject) return "Write a subject before sending.";
  if (noBody) return "Write a message before sending.";
  return null;
}
