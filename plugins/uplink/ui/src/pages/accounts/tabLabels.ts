import type { GuidesView, ScanPhase } from "@freeorbit/plugin-client";
import { percent } from "@freeorbit/plugin-client/format";
import type { StatusState } from "@freeorbit/ui-kit";

/** What a tab shows after its name: a status with its icon, or a plain count (gm-accounts tabs). */
export type TabNote = { text: string; state?: StatusState } | null;

/** The scan tab: "48%" while it runs, Done with its icon after, and nothing before. */
export function scanNote(phase: ScanPhase, done: number, total: number): TabNote {
  if (phase === "running") return { text: percent(done, total) };
  if (phase === "done") return { text: "Done", state: "done" };
  if (phase === "paused") return { text: "Paused", state: "waiting" };
  if (phase === "failed") return { text: "Stopped", state: "failed" };
  return null;
}

/** The tell tab: Not started and Done carry their icons, and a count stays plain. */
export function tellNote(summary: string): TabNote {
  if (!summary) return null;
  if (summary === "Not started") return { text: summary, state: "none" };
  if (summary === "Done") return { text: summary, state: "done" };
  return { text: summary };
}

/** The Guides tab: "Fetching 5 of 12" while a run goes, else how many to find (GM-35.1). */
export function guidesNote(view: GuidesView): TabNote {
  const run = view.run;
  if (run?.state === "running") {
    const done = run.services.filter((s) => s.state !== "waiting" && s.state !== "searching").length;
    return { text: `Fetching ${done} of ${run.services.length}` };
  }
  return { text: `${view.lists.findNew.length} to find` };
}
