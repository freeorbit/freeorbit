/** A test run's fixed day, set by the debug app from FREEORBIT_TODAY. Real runs have none. */
function testDay(): string | null {
  const day = (globalThis as { __FREEORBIT_TODAY__?: unknown }).__FREEORBIT_TODAY__;
  return typeof day === "string" && /^\d{4}-\d{2}-\d{2}$/.test(day) ? day : null;
}

/** Today in the user's own calendar, as `YYYY-MM-DD`. The backend never reads the clock. */
export function today(now?: Date): string {
  if (!now) {
    const fixed = testDay();
    if (fixed) return fixed;
  }
  const at = now ?? new Date();
  const pad = (value: number) => String(value).padStart(2, "0");
  return `${at.getFullYear()}-${pad(at.getMonth() + 1)}-${pad(at.getDate())}`;
}
