import type { CrosslinkPrepare, CrosslinkProduct, CrosslinkSource, CrosslinkState } from "@freeorbit/plugin-client";
import { shortDate } from "@freeorbit/ui-kit/format";

/** "1 source", "5 sources". */
export function sourcesLine(count: number): string {
  return count === 1 ? "1 source" : `${count} sources`;
}

/** The kind of a source, as its row's pill says it. */
export function kindLabel(kind: CrosslinkSource["kind"]): string {
  return kind === "browser" ? "Browser" : kind === "phone" ? "Phone" : "Authenticator";
}

/** A phone cannot export a file (PW-02.4). */
export const PHONE_NOTE =
  "Most phones cannot export a file. Its sign-ins move by syncing to a desktop browser that is a source, or with the manager's phone app.";

/** "Done 16 Dec 2026" for a day the user marked. */
export function doneOn(day: string): string {
  return `Done ${shortDate(day)}`;
}

/** A block's or a part's state as its tag says it, the same on the overview and on Prepare. */
export function stateTag(state: CrosslinkState): { text: string; state: "done" | "progress" | "none" } {
  if (state === "done") return { text: "Done", state: "done" };
  if (state === "in-progress") return { text: "In progress", state: "progress" };
  return { text: "Not started", state: "none" };
}

export type PrepareStepId = "sources" | "manager" | "setup" | "codes";

/**
 * Where each Prepare step stands, the one rule the overview and Prepare both
 * draw from (MOD-436): its done words, or whether it can be done now. Each
 * page adds its own wording for a step not done, as its frame draws it.
 */
export type PrepareStepView = { id: PrepareStepId; done: string | null; ready: boolean };

export function prepareStepViews(prepare: CrosslinkPrepare, sources: number): PrepareStepView[] {
  const manager = prepare.managerName ?? null;
  const setUpOn = prepare.choice.setUpOn ?? null;
  const views: PrepareStepView[] = [
    { id: "sources", done: sources ? sourcesLine(sources) : null, ready: true },
    { id: "manager", done: manager, ready: sources > 0 },
    { id: "setup", done: setUpOn ? doneOn(setUpOn) : null, ready: Boolean(manager) },
  ];
  // Where codes go shows once a ticked source holds codes (D-PW-009).
  // As the frames draw it, codes are picked once the manager is set up.
  if (prepare.needsCodes) views.push({ id: "codes", done: prepare.codesName ?? null, ready: Boolean(setUpOn) });
  return views;
}

/** The first source that holds codes, which is why Where codes go shows (D-PW-009). */
export function codesReason(sources: CrosslinkSource[], products: CrosslinkProduct[]): string | null {
  const holds = new Set(products.filter((p) => p.holdsCodes).map((p) => p.id));
  const first = sources.find((s) => holds.has(s.product));
  return first ? `Needed because ${first.name} is one of your sources.` : null;
}

/** "From our manager list, checked 16 Dec 2026: Bitwarden pricing, …" (PW-03.3): the oldest check, and each row's first source. */
export function snapshotLine(list: string, rows: { checked: string; sources: { label: string }[] }[]): string {
  const checked = rows.map((r) => r.checked).sort()[0];
  const sources = rows.map((r) => r.sources[0]?.label).filter(Boolean);
  return `From our ${list}, checked ${checked ? shortDate(checked) : "recently"}: ${sources.join(", ")}.`;
}

/** The suggested Prepare action's words, on the overview's button (PW-01.3). */
export function prepareAction(prepare: CrosslinkPrepare): string {
  switch (prepare.next) {
    case "sources":
      return "Say where your sign-ins are";
    case "manager":
      return "Choose a manager";
    case "setup":
      return prepare.managerName ? `Set up ${prepare.managerName}` : "Set up your manager";
    case "codes":
      return "Choose where codes go";
    default:
      return "Open";
  }
}
