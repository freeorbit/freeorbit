import type { CopyFolder, CopyView, ItemStatus } from "@dealphabet/plugin-client";
import { percent } from "@dealphabet/plugin-client/format";
import type { StatusState } from "@dealphabet/ui-kit";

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
      return { note: `Done. Imported in ${status.importedInto ?? site}.`, state: "done" };
    case "skipped":
      return { note: "Skipped", state: "skipped" };
    default:
      return { note: `Not started. ${size}.`, state: "none" };
  }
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
