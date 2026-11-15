import type { DraftState, LetterCheck, PlaceholderChange } from "@freeorbit/plugin-client";
import { joinAnd } from "@freeorbit/ui-kit/format";

// DR-20: the words for a reworded letter's check, and which draft belongs to the letter on screen.

/** What the check says under a letter: that it still names everything, or what it no longer names. */
export function checkLine(check: LetterCheck): { ok: boolean; text: string } {
  const parts: string[] = [];
  if (check.missing.length) {
    const named = check.missing.map((label) => `“${label}”`);
    const list = joinAnd(named);
    parts.push(`It no longer names what you chose: ${list}.`);
  }
  if (check.noDeadline) parts.push(`It no longer names the deadline, ${check.noDeadline}.`);
  if (!parts.length) return { ok: true, text: "Still names what you chose and the deadline." };
  return { ok: false, text: parts.join(" ") };
}

/**
 * What the reworded letter did with my details, beside the rights check
 * (DR-20.8): each one it dropped, added, or changed. Null when it kept them all.
 */
export function placeholderLine(changes: PlaceholderChange[]): string | null {
  const said = (kind: PlaceholderChange["change"]) => changes.filter((c) => c.change === kind).map((c) => c.detail);
  const parts: string[] = [];
  const dropped = said("dropped");
  const added = said("added");
  const changed = said("changed");
  if (dropped.length) parts.push(`It left out ${joinAnd(dropped)}.`);
  if (added.length) parts.push(`It added ${joinAnd(added)}, which your letter did not have.`);
  if (changed.length) parts.push(`It changed a detail into ${joinAnd(changed.map((text) => `“${text}”`))}, which is not filled in.`);
  return parts.length ? parts.join(" ") : null;
}

/** The draft, when it is a reword of this request's letter. One for another request, or none, is null. */
export function draftFor(draft: DraftState | null, request: number): DraftState | null {
  if (!draft || draft.asked == null) return null;
  return draft.subject.split("/")[0] === String(request) ? draft : null;
}
