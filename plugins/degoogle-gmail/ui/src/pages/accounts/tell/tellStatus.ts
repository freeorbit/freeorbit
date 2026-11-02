import type { Person, Tell } from "@dealphabet/plugin-client";

/** One person's half of `tell.pending`, for the lists that name who is left. */
export function stillToTell(person: Person): boolean {
  return person.picked && person.outcome !== "sent" && person.outcome !== "told";
}

/** The tab label's status, such as "12 picked" or "10 of 12 sent". */
export function tellStatus(tell: Tell | null): string {
  if (!tell) return "";
  if (tell.nobody) return "Done";
  const picked = tell.people.filter((p) => p.picked).length;
  if (picked === 0) return "Not started";
  const sent = picked - tell.pending;
  if (sent > 0) return `${sent} of ${picked} sent`;
  return `${picked} picked`;
}
