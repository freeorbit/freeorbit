import { useState } from "react";

import { commands, errorText, pickFile, unwrap, type PrepareStatus } from "@freeorbit/plugin-client";

import { PLUGIN } from "../../plugin.ts";
import type { StepId } from "./prepareSteps.ts";

/** What Prepare's archive actions change: the status, the open step, the page's error, and its action runner. */
interface ArchiveHost {
  setStatus: (status: PrepareStatus) => void;
  setStep: (step: StepId) => void;
  setError: (error: string | null) => void;
  run: (action: () => Promise<unknown>) => Promise<boolean>;
}

/** Choosing, reading, forgetting, and resuming the Takeout archive, with a refused pick's error kept apart. */
export function useArchiveActions({ setStatus, setStep, setError, run }: ArchiveHost) {
  const [pickError, setPickError] = useState<string | null>(null);

  async function chooseArchive() {
    setError(null);
    const picked = await pickFile({
      title: "Choose a Takeout archive",
      filters: [{ name: "Takeout archive", extensions: ["zip", "tgz", "gz"] }],
    });
    if (!picked) return;
    // A refused pick is said beside the button that made it (E2E-035).
    setPickError(null);
    try {
      setStatus(await unwrap(commands.uplinkNoteArchive(picked)));
      setStep("connect");
    } catch (err) {
      setPickError(errorText(err));
    }
  }

  async function readArchive() {
    await run(async () => {
      setStatus(await unwrap(commands.uplinkReadArchive()));
      setStep("connect");
    });
  }

  async function forgetArchive() {
    await run(async () => {
      setStatus(await unwrap(commands.uplinkForgetArchive()));
      setStep("connect");
    });
  }

  async function resumeRead() {
    await run(async () => {
      await unwrap(commands.resumeJobs(PLUGIN));
      setStatus(await unwrap(commands.uplinkPrepareStatus()));
    });
  }

  return { pickError, chooseArchive, readArchive, forgetArchive, resumeRead };
}
