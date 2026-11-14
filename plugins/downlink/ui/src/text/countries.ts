import type { CountryChoice, Residence } from "@freeorbit/plugin-client";
import type { StatusState } from "@freeorbit/ui-kit";

/** Where the user lives, as one line: "Germany, Bavaria" or "Netherlands". */
export function residenceLine(residence: Residence): string {
  return residence.stateName ? `${residence.countryName}, ${residence.stateName}` : residence.countryName;
}

/**
 * The Where you live step's note and state, on the overview and on Prepare
 * (DR-02). A country picked but not yet saved has started the step (D-DR-057).
 */
export function residenceStep(
  residence: Residence | null,
  picked: "covered" | "uncovered" | null = null,
): { note: string; state: StatusState } {
  // A picked country that is not covered says so before it is saved, as dr-prepare-not-covered does.
  if (!residence && picked === "uncovered") return { note: "Not covered yet", state: "waiting" };
  if (!residence) return picked ? { note: "In progress", state: "progress" } : { note: "Not started", state: "none" };
  if (!residence.law) return { note: "Not covered yet", state: "waiting" };
  return { note: residenceLine(residence), state: "done" };
}

/** What the picked country and state would mean, before it is saved (DR-02). */
export interface Pick {
  choice: CountryChoice | null;
  /** The state, once one is picked, for a country that has states. */
  state: CountryChoice["states"][number] | null;
  /** Whether the pick can be saved: a country, and a state where it needs one. */
  ready: boolean;
  /** The button's words. */
  useLabel: string;
}

/** Read a pick from the picker's country and state. */
export function readPick(choices: CountryChoice[], country: string, state: string): Pick {
  const choice = choices.find((item) => item.code === country) ?? null;
  const picked = choice?.states.find((item) => item.code === state) ?? null;
  const needsState = Boolean(choice && choice.states.length > 0);
  const ready = Boolean(choice) && (!needsState || picked !== null);
  const name = choice?.inSentence ?? "";
  return {
    choice,
    state: needsState ? picked : null,
    ready,
    useLabel: picked ? `Use ${name}, ${picked.name}` : `Use ${name}`,
  };
}
