import type { LookName, Motion, TitleBar } from "@freeorbit/plugin-client";

/** Whether motion is reduced: the switch, or the system's setting while it
 *  follows the system (APP-26.14). The root attribute and the switch read this. */
export function motionReduced(choice: Motion, systemReduced: boolean): boolean {
  return choice === "reduce" || (choice === "system" && systemReduced);
}

/** Whether a look offers a choice of schemes. Breeze has Breeze and Sage;
 *  Freeorbit has one, Nebula (D-DS-165, D-DS-200). */
export function hasSchemes(look: LookName): boolean {
  return look === "breeze";
}

/** Whether a look draws a sky and glass that Solid panels turns off. Breeze
 *  draws solid panels already (D-DS-214). */
export function hasGlass(look: LookName): boolean {
  return look === "freeorbit";
}

/** What the Solid panels row says (APP-26.15). On a look with no glass the
 *  switch stays, and the note says the look is solid already (D-DS-214). */
export function panelsNote(look: LookName): string {
  return hasGlass(look) ? "Turns the sky and glass off: plain panels on a plain page." : "Breeze has no glass, so its panels are solid already.";
}

/** What the Title bar row says (APP-39.14). The window keeps the frame it
 *  opened with, so a saved choice it does not have yet waits for a restart
 *  (D-DS-176). `framed` is null until the window has said. Where the system's
 *  frame is `fixed`, as on macOS, nothing waits (APP-39.15, D-DS-220). */
export function titleBarNote(saved: TitleBar, framed: boolean | null, fixed = false): { waiting: boolean; note: string } {
  const system = saved === "system";
  if (fixed) return { waiting: false, note: "Your system draws the window's frame and its buttons." };
  if (framed !== null && framed !== system) return { waiting: true, note: "Applies when the app opens again." };
  return {
    waiting: false,
    note: system ? "Your system draws the window's frame and its buttons." : "The look draws the window's buttons, in the page's header.",
  };
}
