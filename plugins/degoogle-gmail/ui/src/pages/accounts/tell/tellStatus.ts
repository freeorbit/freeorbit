import type { Person, Tell } from "@dealphabet/plugin-client";

/** Picked, and not yet sent or told, the same rule as the send job. */
export function stillToTell(person: Person): boolean {
  return person.picked && person.outcome !== "sent" && person.outcome !== "told";
}

/** The tab label's status, such as "12 picked" or "10 of 12 sent". */
export function tellStatus(tell: Tell | null): string {
  if (!tell) return "";
  const picked = tell.people.filter((p) => p.picked);
  const sent = picked.length - picked.filter(stillToTell).length;
  if (tell.nobody) return "Done";
  if (picked.length === 0) return "Not started";
  if (sent > 0) return `${sent} of ${picked.length} sent`;
  return `${picked.length} picked`;
}
