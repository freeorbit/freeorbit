import type { FindRow, GuideCheckRow, RunView, TaskId } from "@freeorbit/plugin-client";
import { counted } from "@freeorbit/ui-kit/format";

import { dollars } from "../../../text/format.ts";

/** A row Find new or Check existing lists: a service, its line, and its tick. */
export type PickRow = {
  organization: string;
  name: string;
  category: string;
  categoryId: string;
  /** The tasks a run would ask, by id. */
  tasks: TaskId[];
  /** Every task a run would ask, by name, the user's own included. */
  taskNames: string[];
  /** Delete account can be asked from the row, or is asked (GM-36.4). */
  deleteOffered?: boolean;
  deleteAsked?: boolean;
  /** Why it is listed. */
  line: string;
  estimateCents: number;
  ticked: boolean;
  held: string | null;
  /** A key service: counted, and listed before Other services (D-GM-236, D-GM-237). Check existing's rows are all key. */
  key: boolean;
};

/** A Find new row's line: why it is listed, then the tasks a run would ask. */
export function findRow(row: FindRow): PickRow {
  const taskNames = [...row.labels, ...row.added.map((task) => task.name)];
  const tasks = taskNames.join(", ");
  // Having no guide is why the row is listed, so it says only the tasks (D-DS-152);
  // a row of mail I only wrote says why it was not ticked first (GM-36.11).
  // Mail to a team address says so, which is why such a row is ticked (D-GM-201).
  const wrote =
    "onlyWrote" in row && row.onlyWrote
      ? " · only mail you wrote, so not ticked first"
      : "wroteTeam" in row && row.wroteTeam
        ? " · you wrote to their team"
        : "";
  const line = row.held
    ? `${row.held} · not listed for fetching`
    : row.why === "no-guide"
      ? `${tasks}${wrote}`
      : `Missing ${tasks}${wrote}`;
  return {
    ...row,
    held: row.held ?? null,
    line,
    taskNames,
    deleteOffered: row.deleteOffered,
    deleteAsked: row.deleteAsked,
  };
}

/** A Check existing row: its line says which guide and why (GM-39.1). */
export function checkRow(row: GuideCheckRow): PickRow {
  // Tasks with the same reason share it, named before it when there are several.
  const reasons = new Map<string, string[]>();
  for (const task of row.tasks) reasons.set(task.why, [...(reasons.get(task.why) ?? []), task.label]);
  const parts = [...reasons].map(([why, tasks]) => (row.tasks.length > 1 ? `${tasks.join(", ")}: ${why}` : why));
  const line = row.held ? `${row.held} · not listed for checking` : parts.join(" · ");
  const tasks = row.tasks.map((task) => task.task);
  return { ...row, held: row.held ?? null, tasks, taskNames: row.tasks.map((task) => task.label), line, key: true };
}

/** Cents as dollars, with no cents when whole, such as "$100" or "$0.10". */
export function roundDollars(cents: number): string {
  return cents % 100 === 0 ? `$${cents / 100}` : dollars(cents);
}

/** The range a cap may take, in cents, as the Guides lists send it (D-GM-120). */
export type CapRange = { min: number; max: number };

/**
 * The cap the user typed, in cents, or null when it is out of the range the
 * backend sends or not a number. It is rounded to cents (D-GM-120).
 */
export function capCents(typed: string, range: CapRange): number | null {
  const value = Number(typed.trim().replace(/^\$/, ""));
  if (typed.trim() === "" || !Number.isFinite(value)) return null;
  const cents = Math.round(value * 100);
  return cents >= range.min && cents <= range.max ? cents : null;
}

/** Ticked rows, and their estimated total in cents (GM-36.6). */
export function ticked(rows: Pick<PickRow, "ticked" | "held" | "estimateCents" | "taskNames">[]): {
  count: number;
  guides: number;
  cents: number;
} {
  const on = rows.filter((row) => row.ticked && row.held === null);
  return {
    count: on.length,
    // A service can hold several guides, one a task; "guides" counts those (UI-014).
    guides: on.reduce((sum, row) => sum + Math.max(row.taskNames.length, 1), 0),
    cents: on.reduce((sum, row) => sum + row.estimateCents, 0),
  };
}

/** A count with its noun, such as "1 step" or "4 steps". */
export function plural(count: number, noun: string): string {
  return counted(count, noun, `${noun}s`);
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
