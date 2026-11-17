import type { Person, TellSummary } from "@freeorbit/plugin-client";

/** One person's half of `tell.pending`, for the lists that name who is left. */
export function stillToTell(person: Person): boolean {
  return person.picked && person.outcome !== "sent" && person.outcome !== "told";
}

/** The tab label's status, such as "12 picked", "10 of 12 sent", or "12 of 12 told". */
export function tellStatus(tell: TellSummary | null): string {
  if (!tell) return "";
  if (tell.nobody) return "Done";
  if (tell.picked === 0) return "Not started";
  const sent = tell.picked - tell.pending;
  if (sent > 0) return `${sent} of ${tell.picked} ${tell.byHand ? "told" : "sent"}`;
  return `${tell.picked} picked`;
}
