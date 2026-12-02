/**
 * Sorted rows gathered into a group per run of one key: a category, a run.
 * The groups are a grouped list's `RowGroup`s, less their rows' drawing
 * (MOD-325). Plain TypeScript, so a page's tests can import it
 * through `@freeorbit/ui-kit/rows`.
 */
export function runsBy<T>(rows: readonly T[], keyOf: (row: T) => string, labelOf: (row: T) => string): { id: string; label: string; rows: T[] }[] {
  const out: { id: string; label: string; rows: T[] }[] = [];
  for (const row of rows) {
    const last = out[out.length - 1];
    const id = keyOf(row);
    if (last && last.id === id) last.rows.push(row);
    else out.push({ id, label: labelOf(row), rows: [row] });
  }
  return out;
}
