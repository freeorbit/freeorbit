// The first-run setup's rules (APP-46, D-APP-145), kept apart from the page so
// they can be tested: where it opens, and when the router sends a launch to it.

import type { SetupStep } from "@freeorbit/plugin-client";

/** The setup's steps in order; `done` is not one of them. */
export const STEPS = ["look", "comfort", "updates", "assistant"] as const;
export type Step = (typeof STEPS)[number];

/** Where a first run's setup opens: the step it was left at (APP-46.12), or the first. */
export function openingStep(saved: SetupStep | null | undefined): Step {
  return saved && saved !== "done" ? saved : "look";
}

/** Whether a launch goes to the setup: the promise passed, the setup not done, and not there already. */
export function needsSetup(privacyAccepted: boolean, saved: SetupStep | null | undefined, path: string): boolean {
  return privacyAccepted && saved !== "done" && !path.startsWith("/setup");
}
