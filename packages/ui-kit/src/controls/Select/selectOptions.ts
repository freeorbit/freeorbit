import type { SelectOption } from "./Select.tsx";

/** Text folded for matching: lower case, with accents taken off ("Ö" is "o"). */
function fold(text: string): string {
  return text.normalize("NFD").replace(/\p{M}/gu, "").toLowerCase();
}

/** The options whose label holds the typed text, in their order. Blank text keeps all. */
export function filterOptions(options: SelectOption[], query: string): SelectOption[] {
  const wanted = fold(query.trim());
  if (!wanted) return options;
  return options.filter((option) => fold(option.label).includes(wanted));
}

/** Whether an option starts a new group, so its heading goes above it. */
export function startsGroup(options: SelectOption[], index: number): boolean {
  const group = options[index]?.group;
  return Boolean(group) && (index === 0 || options[index - 1]?.group !== group);
}
