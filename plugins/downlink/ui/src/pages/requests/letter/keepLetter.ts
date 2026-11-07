/**
 * Save the letter when it differs from the one last kept. `kept` moves only
 * once the save worked, so a failed save is tried again on the next keep
 * (ERR-015). A failure is thrown for the caller to show.
 */
export async function keepLetter(kept: { current: string }, next: string, save: (text: string) => Promise<unknown>): Promise<void> {
  if (next === kept.current || !next.trim()) return;
  await save(next);
  kept.current = next;
}
