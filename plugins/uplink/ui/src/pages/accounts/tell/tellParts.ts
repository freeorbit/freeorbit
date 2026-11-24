import type { Person, Tell } from "@freeorbit/plugin-client";

import { stillToTell } from "./tellStatus.ts";

/** Says what a draft uses and where it goes, as the panel does for a question (GM-30). */
export function draftLine(onThisComputer: boolean, server: string | null, encrypted: boolean): string {
  if (onThisComputer) return "A draft uses only your two addresses and this message, and runs on this computer.";
  return `A draft sends only your two addresses and this message to ${server}${encrypted ? "" : ", not encrypted"}.`;
}

/** A person on the list, with a key from their place in the whole list. */
export interface ShownPerson {
  person: Person;
  key: string;
}

/**
 * The people whose name or address holds the search text. Each keeps the key
 * of its place in the whole list, so a keystroke moves rows rather than
 * remounting them (PERF-064).
 */
export function searchPeople(people: Person[], search: string): ShownPerson[] {
  const want = search.trim().toLowerCase();
  const keyed = people.map((person, n) => ({ person, key: `${person.email ?? person.name}-${n}` }));
  if (!want) return keyed;
  return keyed.filter(({ person: p }) => p.name.toLowerCase().includes(want) || (p.email ?? "").toLowerCase().includes(want));
}

/**
 * A pick shown at once, before the backend answers (D-GM-182): `emails` null
 * picks or unpicks everyone with an address, as Pick all and Pick none do.
 * That mirrors the backend's `tell::pick_all`, which picks each card's first
 * address, the one `Person.email` holds (MOD-308). People it leaves alone
 * keep their objects, so their rows do not redraw.
 */
export function withPicks(tell: Tell, emails: string[] | null, picked: boolean): Tell {
  const named = emails && new Set(emails);
  const people = tell.people.map((p) =>
    p.email && (!named || named.has(p.email)) && p.picked !== picked ? { ...p, picked } : p,
  );
  return { ...tell, people };
}

/**
 * Who can be told, who is picked, and of those who was sent or told, who it
 * failed for, and who is still waiting: those a send or a retry sends to, as
 * the backend's `to_send` does (UI-031, D-GM-180). The one place the Tell tab
 * works out who a send goes to (MOD-310).
 */
export function tellPeople(tell: Pick<Tell, "people">) {
  const withEmail = tell.people.filter((p) => p.email);
  const picked = withEmail.filter((p) => p.picked);
  return {
    withEmail,
    picked,
    sent: picked.filter((p) => !stillToTell(p)),
    failed: picked.filter((p) => p.outcome === "failed"),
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

/** A tick shown at once whose write no read has shown yet (ERR-088). */
export interface PendingPick {
  seq: number;
  emails: string[] | null;
  picked: boolean;
  /** The backend took the write, so a read that starts now has it. */
  written: boolean;
}

/** The ticks a read that starts now will have: those already written. */
export function writtenPicks(pending: PendingPick[]): Set<number> {
  return new Set(pending.filter((p) => p.written).map((p) => p.seq));
}

/**
 * A read's state, with the ticks it began too early to have laid over it, and
 * the ticks still pending after it. A read that began before a tick's write
 * landed cannot undo the tick, so two quick ticks never flicker (ERR-088).
 */
export function settleRead(next: Tell, pending: PendingPick[], writtenAtStart: Set<number>) {
  const still = pending.filter((p) => !writtenAtStart.has(p.seq));
  return { tell: still.reduce((t, p) => withPicks(t, p.emails, p.picked), next), pending: still };
}
