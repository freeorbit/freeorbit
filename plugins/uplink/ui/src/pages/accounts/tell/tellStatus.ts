import type { Person, Tell } from "@freeorbit/plugin-client";

/** One person's half of `tell.pending`, for the lists that name who is left. */
export function stillToTell(person: Person): boolean {
  return person.picked && person.outcome !== "sent" && person.outcome !== "told";
}

/** The tab label's status, such as "12 picked", "10 of 12 sent", or "12 of 12 told". */
export function tellStatus(tell: Tell | null): string {
  if (!tell) return "";
  if (tell.nobody) return "Done";
  const picked = tell.people.filter((p) => p.picked).length;
  if (picked === 0) return "Not started";
  const sent = picked - tell.pending;
  // A message the user sent by hand is told, not sent from here (GM-20).
  const byHand = tell.people.some((p) => p.picked && p.outcome === "told") && !tell.people.some((p) => p.picked && p.outcome === "sent");
  if (sent > 0) return `${sent} of ${picked} ${byHand ? "told" : "sent"}`;
  return `${picked} picked`;
}
