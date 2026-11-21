/**
 * Whether two rows read from the backend show the same thing: the same keys,
 * each value equal, and a list equal item by item. A memoized row compares
 * with this, so a field added to its type is compared too (TEST-047).
 */
export function sameRow(a: object, b: object): boolean {
  const left = a as Record<string, unknown>;
  const right = b as Record<string, unknown>;
  const keys = Object.keys(left);
  if (keys.length !== Object.keys(right).length) return false;
  return keys.every((key) => sameValue(left[key], right[key]));
}

/** Equal values: the same value, lists equal item by item, and plain objects
 * equal field by field, such as a row's added tasks (PERF-059). */
function sameValue(a: unknown, b: unknown): boolean {
  if (a === b) return true;
  if (Array.isArray(a) && Array.isArray(b)) return a.length === b.length && a.every((item, n) => sameValue(item, b[n]));
  if (a && b && typeof a === "object" && typeof b === "object" && !Array.isArray(a) && !Array.isArray(b)) {
    return sameRow(a, b);
  }
  return false;
}
