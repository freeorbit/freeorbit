/** The text to show for a caught error. */
export function errorText(err: unknown): string {
  return err instanceof Error ? err.message : String(err);
}

/** Progress as "42%", or "Running" while the total is not known. */
export function percent(done: number, total: number): string {
  if (total <= 0) return "Running";
  const value = Math.min(100, Math.round((done / total) * 100));
  return `${value}%`;
}

/** A date from Unix seconds, as "2 November 2026" in the user's own order. */
export function longDate(seconds: number): string {
  return new Date(seconds * 1000).toLocaleDateString(undefined, {
    day: "numeric",
    month: "long",
    year: "numeric",
  });
}
