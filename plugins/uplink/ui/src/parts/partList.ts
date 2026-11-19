/** Uplink's parts, in order, with their names: the one list the sidebar and a part's Next both read (MOD-233). */
export const PART_LIST = [
  { id: "prepare", label: "Prepare" },
  { id: "move", label: "Move" },
  { id: "accounts", label: "Accounts" },
  { id: "finish", label: "Finish" },
] as const;

export type PartId = (typeof PART_LIST)[number]["id"];

/** A part's name, as the sidebar shows it. */
export function partLabel(id: PartId): string {
  return PART_LIST.find((part) => part.id === id)?.label ?? id;
}
