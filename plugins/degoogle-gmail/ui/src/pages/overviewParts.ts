import type { Finish, FoundService, ItemStatus, ScanStatus, Tell } from "@dealphabet/plugin-client";
import { percent } from "@dealphabet/plugin-client/format";
import type { StatusState } from "@dealphabet/ui-kit";

import { stillToTell, tellStatus } from "./accounts/tell/tellStatus.ts";

export const NOT_STARTED = "Not started";

/** The Accounts block, worked out from the list and the people told (CS-STATUS). */
export interface AccountsPart {
  status: string;
  state: StatusState;
  services: string;
  servicesState: StatusState;
  tell: string;
  tellState: StatusState;
  done: boolean;
}

/** Whether everyone picked has been told, or the user said there is nobody. */
function everyoneTold(tell: Tell | null): boolean {
  if (!tell) return false;
  if (tell.nobody) return true;
  const picked = tell.people.filter((person) => person.picked);
  return picked.length > 0 && !picked.some(stillToTell);
}

/** The Accounts block from the scan's rows and the Tell tab. */
export function accountsPart(rows: FoundService[], scanned: boolean, tell: Tell | null): AccountsPart {
  const handled = rows.filter((row) => row.status !== "todo").length;
  const servicesDone = rows.length > 0 && handled === rows.length;
  const told = everyoneTold(tell);
  const label = tellStatus(tell) || "Not started";
  const started = handled > 0 || label !== "Not started";
  const done = servicesDone && told;
  return {
    status: done ? "Done" : started ? "In progress" : "Not started",
    state: done ? "done" : started ? "progress" : "none",
    services: scanned && rows.length > 0 ? `${handled} of ${rows.length}` : "After the scan",
    servicesState: servicesDone ? "done" : handled > 0 ? "progress" : "none",
    tell: label,
    tellState: told ? "done" : label === "Not started" ? "none" : "progress",
    done,
  };
}

/** The scan step's note. */
export function scanNote(scan: ScanStatus | null): string {
  if (!scan || scan.phase === "need-archive" || scan.phase === "idle") return NOT_STARTED;
  if (scan.phase === "running") return percent(scan.done, scan.total);
  if (scan.phase === "paused") return "Paused";
  if (scan.phase === "failed") return "Stopped";
  if (scan.services.length === 0) return "None found";
  return `${scan.services.length} found`;
}

// Where the scan stands, for its status icon and color.
export function scanState(scan: ScanStatus | null): StatusState {
  if (!scan || scan.phase === "need-archive" || scan.phase === "idle") return "none";
  if (scan.phase === "running") return "progress";
  if (scan.phase === "paused") return "waiting";
  if (scan.phase === "failed") return "failed";
  return "done";
}

/** The watch step's note. */
export function finishWatchNote(finish: Finish | null): string {
  if (!finish) return NOT_STARTED;
  const waiting = finish.watch.pending.length;
  if (waiting > 0) return `${waiting} to review`;
  if (finish.watch.mode === "takeout") return "Needs a newer Takeout";
  return finish.watch.stopped ? "Stopped" : "Watching";
}

// Where one moved item stands, for its status icon and color.
export function itemState(item: ItemStatus): StatusState {
  switch (item.state) {
    case "saving":
      return "progress";
    case "paused":
    case "saved":
      return "waiting";
    case "failed":
      return "failed";
    case "imported":
      return "done";
    case "skipped":
      return "skipped";
    default:
      return "none";
  }
}

/** One moved item's note on the Move block. */
export function moveNote(item: ItemStatus, site: string): string {
  switch (item.state) {
    case "saving":
      return "Saving the file";
    case "paused":
      return "Saving paused";
    case "failed":
      return "Could not save";
    case "saved":
      return "File saved. Waiting on you.";
    case "imported":
      return `Done. Imported in ${item.importedInto ?? site}.`;
    case "skipped":
      return "Skipped";
    default:
      return "Not started";
  }
}
