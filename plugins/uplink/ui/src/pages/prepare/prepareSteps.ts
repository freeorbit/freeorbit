import type { PrepareStatus, Setup } from "@freeorbit/plugin-client";
import type { IconName, StatusState } from "@freeorbit/ui-kit";

import { bringNote, sizeNote } from "../../text/format.ts";

export type StepId = "connect" | "size" | "choose" | "setup";

/** One row of the step list beside the Prepare page. */
interface PrepareStep {
  id: StepId;
  title: string;
  note: string;
  state?: StatusState;
  icon: IconName;
}

/** The first step's note: the archive's read, or Gmail's connection (GM-26). */
function bringStep(status: PrepareStatus | null): { note: string; state: StatusState } {
  const phase = status?.phase;
  if (status?.mailFromGmail) {
    if (!status.gmail.connected) return { note: "Disconnected. What was read stays.", state: "waiting" };
    if (phase === "ready") return { note: "Connected with IMAP. Read-only.", state: "done" };
    if (phase === "failed") return { note: "Could not read Gmail", state: "failed" };
    return { note: "Reading Gmail…", state: "progress" };
  }
  return {
    note: bringNote(phase),
    state: phase === "ready" ? "done" : phase && phase !== "none" ? "progress" : "none",
  };
}

/** The step list, where each note shows where its step stands, as on gm-prepare-setup. */
export function prepareSteps(
  status: PrepareStatus | null,
  picked: string | undefined,
  setup: Setup | null,
  open: StepId,
): PrepareStep[] {
  return [
    { id: "connect", title: "Bring in your mail", icon: "takeout", ...bringStep(status) },
    {
      id: "size",
      title: "Size of the job",
      icon: "size",
      note: sizeNote(status?.summary, status?.phase, Boolean(status?.mailFromGmail)),
    },
    {
      id: "choose",
      title: "Choose a provider",
      icon: "provider",
      note: picked ? picked : open === "choose" ? "In progress" : "Not started",
      state: picked ? "done" : open === "choose" ? "progress" : "none",
    },
    {
      id: "setup",
      title: "Set up the new account",
      icon: "setup",
      note: setup?.address ? setup.address.address : picked ? "Waiting on you" : "Needs a provider picked.",
      state: setup?.address ? "done" : picked ? "waiting" : "none",
    },
  ];
}
