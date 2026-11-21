import type { CheckRow, CopyView, ItemStatus, MoveItem, MoveView } from "@freeorbit/plugin-client";
import { counted } from "@freeorbit/ui-kit/format";
import type { IconName, StatusState } from "@freeorbit/ui-kit";

import { copyNote, forwardNote, itemNote, NAMES, reviewNote } from "./moveNotes.ts";

export type StepId = MoveItem | "check" | "forward" | "filters";

/** One row of the step list beside the Move page. */
export interface MoveStep {
  id: StepId;
  title: string;
  note: string;
  state?: StatusState;
  icon: IconName;
}

type MoveState = MoveView["state"];
type Note = { note: string; state?: StatusState };

/**
 * With mail from Gmail over IMAP and no archive, a saved-file item has nothing
 * to save from (GM-26). Skipped stays skipped.
 */
export function needsArchive(state: MoveState, item: ItemStatus): boolean {
  return state.mailFromGmail && !state.archive && item.state !== "skipped";
}

/** Differences the user has not settled. With the IMAP copy, mail is checked by folder, not by row. */
export function openDifferences(rows: CheckRow[], copy: CopyView | null) {
  return {
    folders: (copy?.folders ?? []).filter(
      (f) => f.included && f.state === "copied" && f.counted != null && f.counted !== f.count && !f.accepted,
    ),
    rows: rows.filter((row) => row.result === "differs" && !row.accepted && !(copy && row.item === "mail")),
  };
}

/** Whether a count is waiting to be typed. */
function awaitingCount(rows: CheckRow[], copy: CopyView | null): boolean {
  return rows.some((row) => row.result === "waiting" && !(copy && row.item === "mail"));
}

/** What the check waits for next: the copy until every folder is settled, then the imports. */
export function checkWaitsFor(copy: CopyView | null): string {
  if (copy?.folders.some((folder) => folder.included && folder.state === "failed")) return "the retry";
  return copy && !copy.checked ? "the copy" : "an import";
}

/** The check step's note. */
export function checkNote(state: MoveState): Note {
  const copy = state.copy ?? null;
  const open = openDifferences(state.check, copy);
  const [copyDiff] = open.folders;
  const [firstDiff] = open.rows;
  if (state.checkDone) return { note: "Done", state: "done" };
  if (copyDiff) return { note: `${copyDiff.name} differs. Waiting on you.`, state: "waiting" };
  if (firstDiff) return { note: `${NAMES[firstDiff.item]} differs. Waiting on you.`, state: "waiting" };
  // A failed folder holds the check until it is retried (gm-overview-waiting).
  if (checkWaitsFor(copy) === "the retry") return { note: "Ready after the retry.", state: "none" };
  if (awaitingCount(state.check, copy)) return { note: "Waiting on you", state: "waiting" };
  return { note: `Ready after ${checkWaitsFor(copy)}.`, state: "none" };
}

/**
 * The pill on the check step. `rows` leaves out mail when there is a copy. This
 * follows the backend's `check_done`, because the page hands this step the rows
 * and not that flag: a row with `providerName` is one the user imported.
 */
export function checkPill(rows: CheckRow[], copy: CopyView | null): { label: string; tone: StatusState } {
  const settled = (row: CheckRow) =>
    row.skipped ||
    (row.providerName != null && (row.result === "same" || (row.result === "differs" && row.accepted)));
  if ((copy ? copy.checked : rows.length > 0) && rows.every(settled)) return { label: "Done", tone: "done" };
  const open = openDifferences(rows, copy);
  if (open.folders.length > 0 || open.rows.length > 0 || awaitingCount(rows, copy)) {
    return { label: "Waiting on you", tone: "waiting" };
  }
  const anyCopied = copy?.folders.some((f) => f.included && f.state === "copied");
  const anySaved = rows.some((row) => row.saved != null);
  return anyCopied || anySaved ? { label: "In progress", tone: "progress" } : { label: "Not started", tone: "none" };
}

/** The step list, in order, each with where it stands. */
export function moveSteps(state: MoveState, site: string): MoveStep[] {
  const copy = state.copy ?? null;
  const fromArchive = (item: ItemStatus, size: string): Note =>
    needsArchive(state, item) ? { note: "Needs a Takeout archive.", state: "none" } : itemNote(item, site, size);
  return [
    {
      id: "mail",
      title: "Mail",
      icon: "mail",
      ...(copy
        ? copyNote(copy, state.mailFromGmail)
        : fromArchive(state.mail, `${counted(state.messagesInFile, "message", "messages")}`)),
    },
    {
      id: "contacts",
      title: "Contacts",
      icon: "contacts",
      ...fromArchive(state.contactsItem, counted(state.contacts, "contact", "contacts")),
    },
    {
      id: "calendar",
      title: "Calendar",
      icon: "calendar",
      ...fromArchive(state.calendar, counted(state.calendars.length, "calendar", "calendars")),
    },
    { id: "check", title: "Check the copy", icon: "checkCopy", ...checkNote(state) },
    { id: "forward", title: "Forward new mail", icon: "forward", ...forwardNote(state.forward) },
    { id: "filters", title: "Filters and labels", icon: "filters", ...reviewNote(state.review) },
  ];
}

/** The first Move step that waits on the user, which the Move page opens on and the overview names. */
export function firstWaitingStep(state: MoveState, site: string): { id: string; title: string } | null {
  const step = moveSteps(state, site).find((row) => row.state === "waiting" || row.state === "failed");
  return step ? { id: step.id, title: step.title } : null;
}
