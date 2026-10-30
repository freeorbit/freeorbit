import { useEffect, useRef, useState } from "react";

import { commands, errorText, pickFile, unwrap, usePolled, type Finish as FinishState, type RetireChoice } from "@dealphabet/plugin-client";
import { PartHeader, PartLayout, Pill, type StatusState } from "@dealphabet/ui-kit";

import { counted, dayLabel } from "../format.ts";
import { FinishBackup } from "./FinishBackup.tsx";
import { FinishRetire } from "./FinishRetire.tsx";
import { FinishWatch } from "./FinishWatch.tsx";
import styles from "./Finish.module.css";

const PLUGIN = "degoogle-gmail";

type StepId = "watch" | "backup" | "retire";

// The Finish part (GM-21, GM-22, GM-23): watch for missed services, take a
// final backup, then retire Gmail. Every step works with the assistant off.
export function Finish() {
  const [finish, setFinish] = useState<FinishState | null>(null);
  const [step, setStep] = useState<StepId | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const placed = useRef(false);

  usePolled(() => unwrap(commands.gmailFinish()), (last) => (last?.watch.checking ? 700 : 3000), {
    onData: (next) => {
      setFinish(next);
      if (!placed.current) {
        placed.current = true;
        void openFirst(next);
      }
    },
    onError: (err) => setError(errorText(err)),
  });

  useEffect(() => {
    void unwrap(commands.gmailStartJourney()).catch(() => {});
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

  async function run(action: () => Promise<FinishState>): Promise<boolean> {
    setBusy(true);
    setError(null);
    try {
      setFinish(await action());
      return true;
    } catch (err) {
      setError(errorText(err));
      return false;
    } finally {
      setBusy(false);
    }
  }

  async function chooseArchive() {
    const picked = await pickFile({
      title: "Choose a newer Takeout archive",
      filters: [{ name: "Takeout archive", extensions: ["zip", "tgz", "gz"] }],
    });
    if (picked) await run(() => unwrap(commands.gmailWatchTakeout(picked)));
  }

  const done = finish?.retired != null;
  const steps = finish
    ? [
        {
          id: "watch" as const,
          title: "Watch for services you missed",
          icon: "watch" as const,
          note: watchNote(finish),
          state: watchState(finish),
        },
        {
          id: "backup" as const,
          title: "Final Takeout backup",
          icon: "backup" as const,
          note: backupNote(finish),
          state: finish.backup === "done" ? ("done" as const) : finish.backup === "skipped" ? ("skipped" as const) : ("none" as const),
        },
        {
          id: "retire" as const,
          title: "Retire Gmail",
          icon: "retire" as const,
          note: retireNote(finish),
          state: done ? ("done" as const) : finish.backup === "not-started" ? ("none" as const) : ("waiting" as const),
        },
      ]
    : [];

  return (
    <div>
      <PartHeader
        plugin="De-Google Gmail"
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
              onCheck={() => void run(() => unwrap(commands.gmailWatchCheck()))}
              onChooseArchive={() => void chooseArchive()}
              onDecide={(organization, accept) => void run(() => unwrap(commands.gmailWatchDecide(organization, accept)))}
              onStop={(stopped) => void run(() => unwrap(commands.gmailWatchStop(stopped)))}
            />
          )}
          {step === "backup" && (
            <FinishBackup finish={finish} busy={busy} onSet={(state) => void run(() => unwrap(commands.gmailFinishBackup(state)))} />
          )}
          {step === "retire" && (
            <FinishRetire
              finish={finish}
              busy={busy}
              onRetire={(choice: RetireChoice) => run(() => unwrap(commands.gmailRetire(choice)))}
              onOpenBackup={() => open("backup")}
              onOpenAccounts={() => {
                window.location.hash = `#/plugins/${PLUGIN}/accounts`;
              }}
            />
          )}
          {error && (
            <p role="alert" className={styles.error}>
              {error}
            </p>
          )}
        </PartLayout>
      )}
      {!finish && error && (
        <p role="alert" className={styles.error}>
          {error}
        </p>
      )}
    </div>
  );
}

// The step list notes, as on the gm-finish frames.
// Where the watch stands: waiting on the user when there is something to review.
function watchState(finish: FinishState): StatusState {
  if (finish.watch.pending.length > 0 || finish.watch.mode === "takeout") return "waiting";
  return finish.watch.stopped ? "skipped" : "progress";
}

function watchNote(finish: FinishState): string {
  const watch = finish.watch;
  const review = watch.pending.length > 0 ? `${counted(watch.pending.length, "new", "new")} to review.` : "Nothing new.";
  if (watch.mode === "takeout") return watch.pending.length > 0 ? review : "Bring in a newer Takeout.";
  return watch.stopped ? `Stopped. ${review}` : `Watching. ${review}`;
}

function backupNote(finish: FinishState): string {
  const on = finish.backupOn ? ` on ${dayLabel(finish.backupOn)}` : "";
  if (finish.backup === "done") return `Done${on}.`;
  if (finish.backup === "skipped") return `Skipped${on}.`;
  return "Not done yet.";
}

function retireNote(finish: FinishState): string {
  if (finish.retired) return `Finished${finish.retiredOn ? ` on ${dayLabel(finish.retiredOn)}` : ""}.`;
  return finish.backup === "not-started" ? "Waits for the backup." : "Ready. Your choice.";
}
