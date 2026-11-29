import type { IconName } from "@freeorbit/ui-kit";

/** Settings' sections, in the list's order (D-DS-177). Each has its own address, `#/settings/<id>`. */
export const SECTIONS = [
  { id: "general", label: "General", icon: "settings", lead: "How the app opens, and what it does with your data." },
  { id: "appearance", label: "Appearance", icon: "palette", lead: "How the app looks. Each change applies at once." },
  { id: "assistant", label: "Assistant", icon: "assistant", lead: "An optional helper. Everything works without it." },
  { id: "data", label: "Data", icon: "storage", lead: "Where your data is kept, and its backups." },
  { id: "updates", label: "Updates", icon: "update", lead: "This version, and new ones." },
  { id: "about", label: "About", icon: "info", lead: "Freeorbit, its licence, and where to find out more." },
] as const satisfies readonly { id: string; label: string; icon: IconName; lead: string }[];

export type SectionId = (typeof SECTIONS)[number]["id"];

/** A link to one section, typed, so a renamed section fails to build (MOD-370). */
export function settingsLink(section: SectionId) {
  return { to: "/settings/$section", params: { section } } as const;
}

/** The section an address names, or General for one it does not. */
export function sectionOf(id: string | undefined): (typeof SECTIONS)[number] {
  return SECTIONS.find((section) => section.id === id) ?? SECTIONS[0];
}
