import { useState } from "react";

import { commands, errorText, pickFiles, unwrap, type PrepareStatus } from "@freeorbit/plugin-client";

import { PLUGIN } from "../../plugin.ts";
import type { StepId } from "./prepareSteps.ts";

/** What Prepare's archive actions change: the status, the open step, the page's error, and its action runner. */
interface ArchiveHost {
  setStatus: (status: PrepareStatus) => void;
  setStep: (step: StepId) => void;
  setError: (error: string | null) => void;
  run: (action: () => Promise<unknown>) => Promise<boolean>;
}

/**
 * Choosing the Takeout's files, reading them, and forgetting them (GM-01,
 * D-GM-149 to D-GM-155): a refused pick's error is kept apart, beside the
 * button that made it (E2E-035). Why a file was refused by the rules comes
 * back in the status, so it stays in view.
 */
export function useArchiveActions({ setStatus, setStep, setError, run }: ArchiveHost) {
  const [pickError, setPickError] = useState<string | null>(null);

  async function chooseFiles() {
    setError(null);
    const picked = await pickFiles({
      title: "Choose your Takeout's files",
      filters: [{ name: "Takeout archive", extensions: ["zip", "tgz", "gz"] }],
    });
    if (picked.length === 0) return;
    setPickError(null);
    try {
      setStatus((await unwrap(commands.uplinkAddArchiveFiles(picked))).status);
      setStep("connect");
    } catch (err) {
      setPickError(errorText(err));
    }
  }

  async function addOffered() {
    await run(async () => setStatus((await unwrap(commands.uplinkAddOfferedFiles())).status));
  }

  async function removeFile(entry: number) {
    await run(async () => setStatus(await unwrap(commands.uplinkRemoveArchiveFile(entry))));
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

  async function keepMail() {
    await run(async () => setStatus(await unwrap(commands.uplinkKeepMail())));
  }

  async function replaceMail() {
    await run(async () => setStatus(await unwrap(commands.uplinkReplaceMail())));
  }

  return {
    pickError,
    chooseFiles,
    addOffered,
    removeFile,
    readArchive,
    forgetArchive,
    resumeRead,
    keepMail,
    replaceMail,
  };
}
