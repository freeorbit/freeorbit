import type { GuideTab } from "@freeorbit/plugin-client";

/** Which guide a tab shows when it has more than one (GM-38.3, GM-38.4). */
export type Shown = "mine" | "ours" | "found";

/**
 * The guide a tab opens on: the user's own first, then a found guide while it
 * is newer than ours, then ours (GM-38.3, GM-38.4, GM-38.9).
 */
export function opensOn(tab: GuideTab): Shown | null {
  if (tab.own) return "mine";
  if (tab.found && (tab.found.newerThanOurs || tab.ours !== "covered")) return "found";
  if (tab.ours === "covered") return "ours";
  return tab.found ? "found" : null;
}

/** The guides a tab's switch offers, in order. */
export function switchOptions(tab: GuideTab): { value: Shown; label: string }[] {
  const options: { value: Shown; label: string }[] = [];
  if (tab.own) options.push({ value: "mine", label: "Mine" });
  if (tab.ours === "covered") options.push({ value: "ours", label: "Ours" });
  if (tab.found) options.push({ value: "found", label: "Found" });
  return options;
}

/** Whether a tab has more than one guide, and so a switch. */
export function hasSwitch(tab: GuideTab): boolean {
  return switchOptions(tab).length > 1;
}


/**
 * What replacing the user's guide with a found one leaves to go back to: ours
 * only when ours covers the tab (UI-019, as the assistant's dialog says).
 */
export function replaceKeptLine(tab: GuideTab): string {
  return tab.ours === "covered"
    ? "Our guide stays, and Use our guide still brings it back."
    : "We have no guide for it, so what you wrote cannot be brought back.";
}
