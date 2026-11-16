import type { FindRow, RunView } from "@freeorbit/plugin-client";

/** The built-in tasks' names, by id. */
export const TASK_LABELS: Record<string, string> = {
  "change-email": "Change email",
  "other-emails": "Other emails",
  unsubscribe: "Unsubscribe",
  "delete-account": "Delete account",
};

/** Cents as dollars, such as "$0.93". */
export function dollars(cents: number): string {
  return `$${(cents / 100).toFixed(2)}`;
}

/**
 * The cap the user typed, in cents, or null when it is out of range or not a
 * number. It takes $0.10 to $100, rounded to cents (D-GM-120).
 */
export function capCents(typed: string): number | null {
  const value = Number(typed.trim().replace(/^\$/, ""));
  if (typed.trim() === "" || !Number.isFinite(value)) return null;
  const cents = Math.round(value * 100);
  return cents >= 10 && cents <= 10_000 ? cents : null;
}

/** Ticked rows, and their estimated total in cents (GM-36.6). */
export function ticked(rows: FindRow[]): { count: number; cents: number } {
  const on = rows.filter((row) => row.ticked && row.held === null);
  return {
    count: on.length,
    cents: on.reduce((sum, row) => sum + row.estimateCents, 0),
  };
}

/** A count with its noun, such as "1 step" or "4 steps". */
export function plural(count: number, noun: string): string {
  return `${count} ${noun}${count === 1 ? "" : "s"}`;
}

/** "1 service" or "12 services". */
export function services(count: number): string {
  return plural(count, "service");
}

/** "1 guide" or "9 guides". */
export function guides(count: number): string {
  return plural(count, "guide");
}

/** The services a run had not reached when it ended. */
export function notReached(run: RunView): number {
  return run.services.filter((service) => service.state === "waiting").length;
}

/** How many of a run's services are finished, one way or another. */
export function finishedCount(run: RunView): number {
  return run.services.filter((service) => service.state !== "waiting" && service.state !== "searching").length;
}
