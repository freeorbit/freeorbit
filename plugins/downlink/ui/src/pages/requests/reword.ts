import type { DraftState, LetterCheck } from "@freeorbit/plugin-client";

// DR-20: the words for a reworded letter's check, and which draft belongs to the letter on screen.

/** What the check says under a letter: that it still names everything, or what it no longer names. */
export function checkLine(check: LetterCheck): { ok: boolean; text: string } {
  const parts: string[] = [];
  if (check.missing.length) {
    const named = check.missing.map((label) => `“${label}”`);
    const list = named.length > 1 ? `${named.slice(0, -1).join(", ")} and ${named.at(-1)}` : named[0];
    parts.push(`It no longer names what you chose: ${list}.`);
  }
  if (check.noDeadline) parts.push(`It no longer names the deadline, ${check.noDeadline}.`);
  if (!parts.length) return { ok: true, text: "Still names what you chose and the deadline." };
  return { ok: false, text: parts.join(" ") };
}

/** The draft, when it is a reword of this request's letter. One for another request, or none, is null. */
export function draftFor(draft: DraftState | null, request: number): DraftState | null {
  if (!draft || draft.asked == null) return null;
  return draft.subject.split("/")[0] === String(request) ? draft : null;
}
