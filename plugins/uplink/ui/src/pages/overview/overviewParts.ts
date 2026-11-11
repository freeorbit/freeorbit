import type {
  Finish,
  FoundService,
  ItemStatus,
  MoveView,
  PrepareStatus,
  ReadPhase,
  ScanPhase,
  ScanStatus,
  Tell,
} from "@freeorbit/plugin-client";
import { percent } from "@freeorbit/plugin-client/format";
import type { StatusState } from "@freeorbit/ui-kit";

import { bringNote, sizeNote } from "../../text/format.ts";
import { stillToTell, tellStatus } from "../accounts/tell/tellStatus.ts";
import { copyNote } from "../move/moveNotes.ts";
import { checkNote, checkWaitsFor, moveSteps } from "../move/moveSteps.ts";

export const NOT_STARTED = "Not started";

/** The parts of the journey, one block each. */
export const PARTS = 4;

/** One line on a block: its words, and the state behind them. */
export interface PartStep {
  status: string;
  state: StatusState;
}

/** The summary's word for the whole journey. */
export function overallStatus(partsDone: number, begun: boolean): string {
  if (partsDone === PARTS) return "Done";
  return begun || partsDone > 0 ? "In progress" : NOT_STARTED;
}

/** The Prepare block's read step. */
export function bringStep(phase: ReadPhase | undefined): PartStep {
  switch (phase) {
    case undefined:
    case "none":
      return { status: NOT_STARTED, state: "none" };
    case "ready":
      return { status: bringNote(phase), state: "done" };
    case "failed":
      return { status: bringNote(phase), state: "failed" };
    case "paused":
      return { status: bringNote(phase), state: "waiting" };
    default:
      return { status: bringNote(phase), state: "progress" };
  }
}

/** The Prepare block's size step, which has words once a read has begun. */
export function sizeStep(status: PrepareStatus | null): PartStep {
  const phase = status?.phase;
  const reading = phase === "running" || phase === "paused";
  return {
    status: status?.summary || reading ? sizeNote(status?.summary, phase, status?.mailFromGmail) : NOT_STARTED,
    state: phase === "ready" ? "done" : "none",
  };
}

type MoveState = MoveView["state"];

/** The Move block's own status, from every step on the Move page (CS-STATUS). */
export function movePart(state: MoveState | null, site: string): PartStep {
  if (state?.checkDone) return { status: "Done", state: "done" };
  const states = state ? moveSteps(state, site).map((step) => step.state ?? "none") : [];
  if (states.includes("waiting") || states.includes("failed")) return { status: "Waiting on you", state: "waiting" };
  if (states.some((step) => step !== "none")) return { status: "In progress", state: "progress" };
  return { status: NOT_STARTED, state: "none" };
}

/** The Move block's mail line. With the IMAP copy nothing is saved to a file, so it speaks of the copy. */
export function mailStep(state: MoveState, site: string): PartStep {
  if (!state.copy) return { status: moveNote(state.mail, site), state: itemState(state.mail) };
  const { note, state: copied = "none" } = copyNote(state.copy, false);
  return { status: note, state: copied };
}

/** The Move block's check line. */
export function checkStep(state: MoveState): PartStep {
  const { note, state: check = "none" } = checkNote(state);
  return check === "none"
    ? { status: `After ${checkWaitsFor(state.copy ?? null)}`, state: check }
    : { status: note, state: check };
}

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

/** Whether anyone is picked, or the user said there is nobody. */
function tellBegun(tell: Tell | null): boolean {
  return Boolean(tell && (tell.nobody || tell.people.some((person) => person.picked)));
}

/** The Accounts status from the scan's rows and phase and the Tell tab, on the Overview and on the Accounts page. */
export function accountsPart(rows: FoundService[], phase: ScanPhase | undefined, tell: Tell | null): AccountsPart {
  const handled = rows.filter((row) => row.status !== "todo").length;
  const servicesDone = rows.length > 0 && handled === rows.length;
  const told = everyoneTold(tell);
  const telling = tellBegun(tell);
  const scanBegun = phase !== undefined && phase !== "need-archive" && phase !== "idle";
  const started = scanBegun || handled > 0 || telling;
  const done = servicesDone && told;
  return {
    status: done ? "Done" : started ? "In progress" : NOT_STARTED,
    state: done ? "done" : started ? "progress" : "none",
    services: phase === "done" && rows.length > 0 ? `${handled} of ${rows.length}` : "After the scan",
    servicesState: servicesDone ? "done" : handled > 0 ? "progress" : "none",
    tell: telling ? tellStatus(tell) : NOT_STARTED,
    tellState: told ? "done" : telling ? "progress" : "none",
    done,
  };
}

/** The Accounts block's note. `needsMail` is set when the words go before a link to Prepare. */
export function accountsNote(scan: ScanStatus | null, fromGmail: boolean): { text: string; needsMail: boolean } {
  if (!scan || scan.phase === "need-archive") {
    return { text: fromGmail ? "Needs your mail." : "Needs a Takeout archive.", needsMail: true };
  }
  if (scan.phase === "idle") {
    return { text: fromGmail ? "Scan your mail for services." : "Scan the archive for services.", needsMail: false };
  }
  if (scan.phase !== "done") return { text: "The scan reads headers only.", needsMail: false };
  const next = scan.services.find((row) => row.status === "todo");
  if (!next) return { text: "Every service is handled.", needsMail: false };
  return { text: `Next on the list: ${next.name}, ${next.category}.`, needsMail: false };
}

/** The scan step's note. */
export function scanNote(scan: ScanStatus | null): string {
  if (!scan || scan.phase === "need-archive" || scan.phase === "idle") return NOT_STARTED;
  if (scan.phase === "running") return percent(scan.done, scan.total);
  if (scan.phase === "paused") return "Paused";
  if (scan.phase === "failed") return "Stopped";
  if (scan.services.length === 0) return "None found";
  return `Done, ${scan.services.length} found`;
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

/** The page lead: the two addresses once the move has them (gm-overview-guided). */
export function overviewLead(oldAddress: string | null | undefined, newAddress: string | null | undefined): string {
  const rest = "Do the parts in any order. A part that needs another one first says so.";
  if (oldAddress && newAddress) return `Moving ${oldAddress} to ${newAddress}. ${rest}`;
  if (oldAddress) return `Move ${oldAddress} to a new provider. ${rest}`;
  return `Move your email, for Gmail™. ${rest}`;
}

/** The part the overview points at, and how it stands. */
export interface Focus {
  name: string;
  state: StatusState;
  /** The provider does the import, so waiting means waiting on that import. */
  imports: boolean;
}

/** The Overall line: "1 of 4 parts done. Move is waiting on you." (gm-overview frames). */
export function overallLine(partsDone: number, begun: boolean, focus: Focus | null): string {
  if (partsDone === PARTS) return `Done. ${PARTS} of ${PARTS} parts done.`;
  if (!begun && partsDone === 0) return `Not started. 0 of ${PARTS} parts done.`;
  const done = `${partsDone} of ${PARTS} parts done.`;
  if (!focus) return done;
  if (focus.state === "waiting" || focus.state === "failed") {
    return `${done} ${focus.name} is waiting on ${focus.imports ? "your import" : "you"}.`;
  }
  if (focus.state === "progress") return `${done} ${focus.name} is under way.`;
  return done;
}

/** Prepare's line once it is done: what was read, and what was picked and set up. */
export function prepareSummary(provider: string | undefined, address: string | undefined, fromGmail: boolean): string {
  const read = fromGmail ? "Your Gmail was read over IMAP, read-only." : "Your Takeout was read, read-only.";
  if (!provider || !address) return read;
  return `${read} You picked ${provider} and set up ${address}.`;
}

/** The first Move step that waits on the user, which the Move page opens on and the overview names. */
export function firstWaitingStep(state: MoveState, site: string): { id: string; title: string } | null {
  const step = moveSteps(state, site).find((row) => row.state === "waiting" || row.state === "failed");
  return step ? { id: step.id, title: step.title } : null;
}

/** Move's line while it runs or waits, in place of its description. Null keeps the description. */
export function moveSummary(state: MoveState, site: string): string | null {
  const copy = state.copy ?? null;
  if (copy && copy.phase === "running" && copy.total > 0) {
    return `Copying mail. ${copy.done.toLocaleString()} of ${copy.total.toLocaleString()} messages. ${percent(copy.done, copy.total)}`;
  }
  if (!copy && state.mail.state === "saved") {
    return `Your mail file is saved. Import it in ${site}, then come back and say it is done.`;
  }
  if (state.forward.added && !state.forward.confirmed) {
    return `Google sent a confirmation to your new address. Confirm it in ${site}, then turn forwarding on.`;
  }
  return null;
}

/** Accounts' line once services are found: "90 of 142 services handled. 52 to do." and its share. */
export function accountsProgress(rows: FoundService[]): { line: string; share: number } | null {
  if (rows.length === 0) return null;
  const handled = rows.filter((row) => row.status !== "todo").length;
  return {
    line: `${handled} of ${rows.length} services handled. ${rows.length - handled} to do.`,
    share: handled / rows.length,
  };
}

/** Finish's watch and retire lines before the move is done, as the overview frames word them. */
export function finishBeforeMove(moveStarted: boolean, forwardingOn: boolean): { watch: string; retire: string } | null {
  if (!moveStarted) return { watch: NOT_STARTED, retire: NOT_STARTED };
  if (!forwardingOn) return { watch: "Needs forwarding on", retire: "Needs Move done" };
  return null;
}

/** A Move step's note and state, by its id, as the Move page shows it. */
function stepById(state: MoveState, site: string, id: string): PartStep {
  const step = moveSteps(state, site).find((row) => row.id === id);
  return { status: step?.note ?? NOT_STARTED, state: step?.state ?? "none" };
}

/** The Move block's forwarding line. */
export function forwardStep(state: MoveState): PartStep {
  return stepById(state, "", "forward");
}

/** The Move block's filters line. */
export function filtersStep(state: MoveState, site: string): PartStep {
  return stepById(state, site, "filters");
}
