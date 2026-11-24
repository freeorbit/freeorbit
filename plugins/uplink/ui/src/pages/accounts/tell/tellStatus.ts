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

/**
 * Results' people (UI-031): everyone picked with an address, those sent or
 * told, those it failed for, and those left, whom a send or a retry sends to,
 * as the backend's `to_send` does (D-GM-180).
 */
export function tellResults(people: Person[]) {
  const picked = people.filter((p) => p.picked && p.email);
  return {
    picked,
    sent: picked.filter((p) => !stillToTell(p)),
    failed: picked.filter((p) => p.outcome === "failed"),
    left: picked.filter(stillToTell),
  };
}

/** Results' send button (D-GM-180): "Retry the 2" when only failed people are left, else "Send to the 3 left". */
export function retryLabel(failed: number, left: number): string {
  return failed === left ? `Retry the ${left}` : `Send to the ${left} left`;
}

/**
 * Whether Results is open after a read (ERR-084): the tab's first read opens
 * it when anyone picked has failed, and any later read leaves the tab where
 * the user put it, so "Tell more people" stays put.
 */
export function resultsAfterRead(open: boolean, firstRead: boolean, people: Person[]): boolean {
  if (!firstRead) return open;
  return people.some((p) => p.picked && p.outcome === "failed");
}
