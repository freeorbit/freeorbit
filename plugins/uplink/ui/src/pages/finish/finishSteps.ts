import type { Finish } from "@freeorbit/plugin-client";
import type { IconName, StatusState } from "@freeorbit/ui-kit";
import { counted } from "@freeorbit/ui-kit/format";

import { dayLabel, watchState } from "../../text/format.ts";

export type StepId = "watch" | "backup" | "retire";

/** One row of the step list beside the Finish page. */
interface FinishStep {
  id: StepId;
  title: string;
  icon: IconName;
  note: string;
  state: StatusState;
}

/** The step list, where each note and state shows where its step stands, as on the gm-finish frames. */
export function finishSteps(finish: Finish): FinishStep[] {
  return [
    {
      id: "watch",
      title: "Watch for services you missed",
      icon: "watch",
      note: watchNote(finish),
      state: watchState(finish),
    },
    {
      id: "backup",
      title: "Final Takeout backup",
      icon: "archive",
      note: backupNote(finish),
      state: finish.backup === "done" ? "done" : finish.backup === "skipped" ? "skipped" : "none",
    },
    {
      id: "retire",
      title: "Retire Gmail",
      icon: "retire",
      note: retireNote(finish),
      state: finish.retired != null ? "done" : finish.backup === "not-started" ? "none" : "waiting",
    },
  ];
}

// The step list notes, as on the gm-finish frames.
function watchNote(finish: Finish): string {
  const watch = finish.watch;
  const review = watch.pending.length > 0 ? `${counted(watch.pending.length, "new", "new")} to review.` : "Nothing new.";
  if (watch.mode === "takeout") return watch.pending.length > 0 ? review : "Bring in a newer Takeout.";
  return watch.stopped ? `Stopped. ${review}` : `Watching. ${review}`;
}

function backupNote(finish: Finish): string {
  const on = finish.backupOn ? ` on ${dayLabel(finish.backupOn)}` : "";
  if (finish.backup === "done") return `Done${on}.`;
  if (finish.backup === "skipped") return `Skipped${on}.`;
  return "Not done yet.";
}

function retireNote(finish: Finish): string {
  if (finish.retired) return `Finished${finish.retiredOn ? ` on ${dayLabel(finish.retiredOn)}` : ""}.`;
  return finish.backup === "not-started" ? "Waits for the backup." : "Ready. Your choice.";
}
