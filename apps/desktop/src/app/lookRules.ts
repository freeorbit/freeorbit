import type { LookName, Motion } from "@freeorbit/plugin-client";

/** Whether motion is reduced: the switch, or the system's setting while it
 *  follows the system (APP-26.14). The root attribute and the switch read this. */
export function motionReduced(choice: Motion, systemReduced: boolean): boolean {
  return choice === "reduce" || (choice === "system" && systemReduced);
}

/** Whether a look offers a choice of schemes. Breeze has Breeze and Sage;
 *  Freeorbit has one, Deep orbit (D-DS-165). */
export function hasSchemes(look: LookName): boolean {
  return look === "breeze";
}
