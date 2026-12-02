import { useEffect, useRef, useState } from "react";

import {
  commands,
  openPart,
  pickFile,
  unwrap,
  useAction,
  useLiveLoad,
  pluginJobs,
  type Finish as FinishState,
  type RetireChoice,
} from "@freeorbit/plugin-client";
import { ErrorLine, LoadFailed, PartHeader, PartLayout, Pill, Placeholder } from "@freeorbit/ui-kit";

import { PLUGIN } from "../../plugin.ts";
import { FinishBackup } from "./FinishBackup.tsx";
import { FinishRetire } from "./FinishRetire.tsx";
import { finishSteps, type StepId } from "./finishSteps.ts";
import { FinishWatch } from "./FinishWatch.tsx";
import styles from "./Finish.module.css";

// The Finish part (GM-21, GM-22, GM-23): watch for missed services, take a
// final backup, then retire Gmail. Every step works with the assistant off.
export function Finish() {
  const [finish, setFinish] = useState<FinishState | null>(null);
  const [step, setStep] = useState<StepId | null>(null);
  const { busy, error, run: act } = useAction();
  const placed = useRef(false);

  // A read's error stays apart from an action's, and leaves with the next good read (ERR-086).
  const { loadError, retry } = useLiveLoad(() => unwrap(commands.uplinkFinish()), pluginJobs(PLUGIN), (next) => {
    setFinish(next);
    if (!placed.current) {
      placed.current = true;
      void openFirst(next);
    }
  });

  useEffect(() => {
    void unwrap(commands.uplinkStartJourney()).catch(() => {});
  }, []);

  async function openFirst(state: FinishState) {
    let saved: string | null = null;
    try {
      const place = await unwrap(commands.journeyPlace());
      if (place?.pluginId === PLUGIN && place.part === "finish") saved = place.item;
    } catch {
      saved = null;
    }
    if (saved === "watch" || saved === "backup" || saved === "retire") setStep(saved);
    else if (state.watch.pending.length > 0) setStep("watch");
    else setStep(state.backup === "not-started" ? "backup" : "retire");
  }

  function open(next: StepId) {
    setStep(next);
    void unwrap(commands.setJourneyPlace(PLUGIN, "finish", next)).catch(() => {});
  }

  const run = (action: () => Promise<FinishState>) => act(async () => setFinish(await action()));

  async function chooseArchive() {
    const picked = await pickFile({
      title: "Choose a newer Takeout archive",
      filters: [{ name: "Takeout archive", extensions: ["zip", "tgz", "gz"] }],
    });
    if (picked) await run(() => unwrap(commands.uplinkWatchTakeout(picked)));
  }

  const done = finish?.retired != null;
  const steps = finish ? finishSteps(finish) : [];

  return (
    <div className={styles.page}>
      <PartHeader
        plugin="Uplink"
        pluginHref={`#/plugins/${PLUGIN}`}
        title="Finish"
        pill={<Pill tone={done ? "done" : "progress"}>{done ? "Done" : "In progress"}</Pill>}
        lead="Catch services you missed, take a final Google backup, then decide what happens to Gmail."
      />
      {finish && step && (
        <PartLayout steps={steps} open={step} onOpen={open}>
          {step === "watch" && (
            <FinishWatch
              finish={finish}
              busy={busy}
              onCheck={() => void run(() => unwrap(commands.uplinkWatchCheck()))}
              onChooseArchive={() => void chooseArchive()}
              onDecide={(organization, accept) => void run(() => unwrap(commands.uplinkWatchDecide(organization, accept)))}
              onStop={(stopped) => void run(() => unwrap(commands.uplinkWatchStop(stopped)))}
            />
          )}
          {step === "backup" && (
            <FinishBackup finish={finish} busy={busy} onSet={(state) => void run(() => unwrap(commands.uplinkFinishBackup(state)))} />
          )}
          {step === "retire" && (
            <FinishRetire
              finish={finish}
              busy={busy}
              onRetire={(choice: RetireChoice) => run(() => unwrap(commands.uplinkRetire(choice)))}
              onOpenBackup={() => open("backup")}
              onOpenAccounts={() => openPart(PLUGIN, "accounts")}
            />
          )}
          <ErrorLine text={error} className={styles.error} />
          <ErrorLine text={loadError} className={styles.error} />
        </PartLayout>
      )}
      {!finish && !loadError && <Placeholder state="loading">Loading Finish…</Placeholder>}
      {!finish && loadError && (
        <LoadFailed title="Could not load Finish" error={loadError} onRetry={retry} />
      )}
    </div>
  );
}
