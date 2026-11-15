import type { CopyFolder, CopyPhase, CopyView, Forward, ItemStatus, MoveItem, MoveState, Review } from "@freeorbit/plugin-client";
import { percent } from "@freeorbit/plugin-client/format";
import { counted } from "@freeorbit/ui-kit/format";
import type { StatusState } from "@freeorbit/ui-kit";

export const NAMES: Record<MoveItem, string> = { mail: "Mail", contacts: "Contacts", calendar: "Calendar" };

/** Whether a save or the copy is running. The copy shows as mail saving. */
export function moveRunning(state: MoveState | undefined): boolean {
  return !!state && [state.mail, state.contactsItem, state.calendar].some((item) => item.state === "saving");
}

/** The Mail step's note when this app copies over IMAP (GM-26 names Gmail). */
export function copyNote(copy: CopyView, fromGmail: boolean): { note: string; state?: StatusState } {
  const ticked = copy.folders.filter((f) => f.included);
  const copied = ticked.reduce((sum, f) => sum + f.copied, 0);
  const failed = ticked.filter((f) => f.state === "failed").length;
  switch (copy.phase) {
    case "running": {
      const pct = copy.copies ? Math.round((copied / copy.copies) * 100) : 0;
      return { note: `Copying, ${pct}%.${failed ? ` ${failed} failed.` : ""}`, state: "progress" };
    }
    case "paused":
      return { note: "Copying paused", state: "waiting" };
    case "failed":
      return { note: `${failed} ${failed === 1 ? "folder" : "folders"} failed. Retry it.`, state: "failed" };
    case "done":
      return { note: `Done. ${copied.toLocaleString()} of ${copy.copies.toLocaleString()} copied.`, state: "done" };
    case "ready":
      return {
        note: fromGmail ? `Ready. ${ticked.length} folders, from Gmail over IMAP.` : `Ready. ${ticked.length} folders.`,
        state: "waiting",
      };
    default:
      return { note: "Not started. Connect first.", state: "none" };
  }
}

/** The pill on the Mail step, in the same words each time. */
export function copyPill(copy: CopyView): { label: string; tone: StatusState } {
  const failed = copy.folders.filter((f) => f.included && f.state === "failed");
  switch (copy.phase) {
    case "running":
      return { label: "Copying", tone: "progress" };
    case "paused":
      return { label: "Paused", tone: "waiting" };
    case "failed":
      return { label: `${failed.length} ${failed.length === 1 ? "folder" : "folders"} failed`, tone: "failed" };
    case "done":
      return { label: "Done", tone: "done" };
    case "ready":
      return { label: "Ready", tone: "waiting" };
    default:
      return { label: "Not started", tone: "none" };
  }
}

/** A saved-file item's note in the step list. */
export function itemNote(status: ItemStatus, site: string, size: string): { note: string; state?: StatusState } {
  switch (status.state) {
    case "saving":
      return { note: status.total > 0 ? `Saving, ${percent(status.done, status.total)}` : "Saving…", state: "progress" };
    case "paused":
      return { note: "Saving paused", state: "waiting" };
    case "failed":
      return { note: "Could not save", state: "failed" };
    case "saved":
      return { note: "File saved. Waiting on you.", state: "waiting" };
    case "imported":
      return {
        note: status.copied ? `Done. Copied to ${status.importedInto}.` : `Done. Imported in ${status.importedInto ?? site}.`,
        state: "done",
      };
    case "skipped":
      return { note: "Skipped", state: "skipped" };
    default:
      return { note: `Not started. ${size}.`, state: "none" };
  }
}

/** Whether a copied folder's count at the provider matches the archive. */
export function copyMatches(folder: CopyFolder) {
  return folder.state === "copied" && folder.counted !== null && folder.counted !== undefined && folder.counted === folder.count;
}

/** How a folder's count compares, in words. */
export function copyResult(folder: CopyFolder, site: string) {
  if (folder.state !== "copied") return "Not copied yet.";
  if (folder.counted === null || folder.counted === undefined) return "Count again to check.";
  const diff = folder.counted - folder.count;
  if (diff === 0) return "Same.";
  const text = `${Math.abs(diff).toLocaleString()} ${diff < 0 ? "fewer" : "more"} at ${site}.`;
  return folder.accepted ? `${text} Accepted.` : text;
}

/** The Forward step's note in the step list. */
export function forwardNote(forward: Forward): { note: string; state?: StatusState } {
  if (forward.turnedOn) {
    return {
      note: forward.keepCopy ? "On in Gmail. You kept a copy." : "On in Gmail. Gmail's copy is deleted.",
      state: "done",
    };
  }
  if (forward.added) return { note: "Waiting on you", state: "waiting" };
  return { note: "Not started. Can start now.", state: "none" };
}

/** The Filters step's note in the step list. */
export function reviewNote(review: Review): { note: string; state?: StatusState } {
  const rows = [...review.filters, ...review.labels];
  const marked = rows.filter((row) => row.mark).length;
  if (marked === 0) {
    const filters = review.filterFile ? `${counted(review.filters.length, "filter", "filters")}, ` : "";
    return { note: `Not started. ${filters}${counted(review.labels.length, "label", "labels")}.`, state: "none" };
  }
  return { note: `${marked} of ${rows.length} marked`, state: "progress" };
}

/** The line over the progress: what the copy is doing, never "Copied" for folders still to go. */
export function leadLine(phase: CopyPhase, ticked: CopyFolder[], address: string): string {
  const folders = (n: number) => `${n} ${n === 1 ? "folder" : "folders"}`;
  const done = ticked.filter((f) => f.state === "copied").length;
  const failed = ticked.filter((f) => f.state === "failed").length;
  if (phase === "running") return `Copying ${folders(ticked.length)} to ${address}.`;
  if (phase === "paused") return `Copying ${folders(ticked.length)} to ${address} is paused. ${done} done so far.`;
  if (failed > 0) return `Copied ${done} of ${folders(ticked.length)} to ${address}. ${failed} failed.`;
  return `Copied ${folders(ticked.length)} to ${address}.`;
}
