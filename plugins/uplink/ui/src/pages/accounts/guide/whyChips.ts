/**
 * The web addresses the open row shows before "+N" (GM-13, GM-43): a merged
 * row's parts, so each part is named, then the rest of what its mail came
 * from. A row of its own shows the first one.
 */
export function whyChips(
  seen: string[],
  parts: string[],
  all: boolean,
): { shown: string[]; more: number } {
  const first = parts.length > 1 ? parts : seen.slice(0, 1);
  const rest = seen.filter((value) => !first.includes(value));
  return { shown: all ? [...first, ...rest] : first, more: all ? 0 : rest.length };
}
