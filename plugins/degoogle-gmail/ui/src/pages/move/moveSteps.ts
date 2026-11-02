import type { ItemStatus, MoveItem, MoveView } from "@dealphabet/plugin-client";
import { counted } from "@dealphabet/ui-kit/format";
import type { IconName, StatusState } from "@dealphabet/ui-kit";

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

/** The check step's note. With the IMAP copy, mail is checked by folder, not by row. */
function checkNote(state: MoveState): Note {
  const copy = state.copy ?? null;
  const copyDiff = copy?.folders.find(
    (f) => f.included && f.state === "copied" && f.counted != null && f.counted !== f.count && !f.accepted,
  );
  const firstDiff = state.check.find(
    (row) => row.result === "differs" && !row.accepted && !(copy && row.item === "mail"),
  );
  if (state.checkDone) return { note: "Done", state: "done" };
  if (copyDiff) return { note: `${copyDiff.name} differs. Waiting on you.`, state: "waiting" };
  if (firstDiff) return { note: `${NAMES[firstDiff.item]} differs. Waiting on you.`, state: "waiting" };
  if (state.check.some((row) => row.result === "waiting" && !(copy && row.item === "mail"))) {
    return { note: "Waiting on you", state: "waiting" };
  }
  return { note: "Ready after an import.", state: "none" };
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
        : fromArchive(state.mail, `${state.messagesInFile.toLocaleString()} messages`)),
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
