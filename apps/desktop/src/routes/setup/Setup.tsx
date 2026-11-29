import { useNavigate } from "@tanstack/react-router";
import { useEffect, useState } from "react";

import {
  appWindow,
  commands,
  unwrap,
  useAction,
  type AppState,
  type UpdateState,
} from "@freeorbit/plugin-client";
import { Button, ErrorLine, InfoList, InfoRow, PageHeader, Pill } from "@freeorbit/ui-kit";

import { useAppState } from "../../app/appState.tsx";
import { titleBarNote } from "../../app/lookRules.ts";
import { openingStep, STEPS, type Step } from "../../app/setupRules.ts";
import { AppLogo } from "../../shell/AppLogo.tsx";
// The setup is part of first run, drawn on the same full-screen layout (D-DS-185).
import styles from "../first-run/FirstRun.module.css";
import { AccentRow, LookChoiceRow, LookPicker, MotionRow, ThemeRow, TitleBarRow, useLookSave } from "../settings/AppearanceSection.tsx";
import { UpdateCheckRow } from "../settings/UpdatesGroup.tsx";
import { settingsLink } from "../settings/sections.ts";

// app-setup-look, -look-breeze, -comfort, -updates, -assistant, and
// -assistant-restart (D-DS-185). APP-46: a short setup after the privacy
// promise on a fresh install. Every choice is the same setting as in Settings
// and applies as it is made; Next saves the step reached, so a quit reopens it
// there. Run setup again (`again`) goes through the same steps from the first,
// and changes nothing about where a first run's setup is.
export function Setup({ again = false }: { again?: boolean }) {
  const { state, setState, reducedMotion } = useAppState();
  const navigate = useNavigate();
  const { busy, error, run } = useAction();
  const [local, setLocal] = useState<Step>("look");
  const [framed, setFramed] = useState<boolean | null>(null);
  const [updates, setUpdates] = useState<UpdateState | null>(null);

  useEffect(() => {
    appWindow
      .framed()
      .then(setFramed)
      .catch(() => setFramed(null));
    unwrap(commands.updateState())
      .then(setUpdates)
      .catch(() => setUpdates(null));
  }, []);

  const step = again ? local : openingStep(state.setupStep);
  const index = STEPS.indexOf(step);
  const save = (action: () => Promise<AppState>) => run(async () => setState(await action()));
  const { choose, setLook } = useLookSave(save);
  const restartWaits = titleBarNote(state.look.titleBar, framed).waiting;

  async function go(to: Step) {
    if (again) setLocal(to);
    else await save(() => unwrap(commands.setSetupStep(to)));
  }

  // Finish, or Skip setup: the choices are already saved, so only the place moves.
  async function finish(restart: boolean) {
    await run(async () => {
      if (!again) setState(await unwrap(commands.setSetupStep("done")));
      if (restart) await commands.restartApp();
      else await navigate(again ? settingsLink("general") : { to: "/catalog" });
    });
  }

  const last = index === STEPS.length - 1;
  const titles: Record<Step, [string, string]> = {
    look: ["Make it look your way", "Pick how Freeorbit looks. The app changes as you pick, and everything here is in Settings later."],
    comfort: ["Easy on your eyes", "Text, spacing, and motion, and the window's frame."],
    updates: [
      "New versions",
      "Freeorbit can look for a new version each time it opens. It installs one only when you say so, and only when its signature is Freeorbit's.",
    ],
    assistant: ["An assistant, only if you want one", "Freeorbit has an optional helper. You do not need to decide anything now."],
  };

  return (
    <div className={styles.page}>
      <div className={styles.brand} data-tauri-drag-region="deep">
        <AppLogo size={24} />
        Freeorbit
      </div>
      <div className={step === "look" ? `${styles.body} ${styles.wide}` : styles.body}>
        <PageHeader eyebrow={`Setup · step ${index + 1} of ${STEPS.length}`} title={titles[step][0]} lead={titles[step][1]} />
        {step === "look" && (
          <>
            <LookPicker look={state.look.name} busy={busy} onPick={(value) => setLook("name", value)} note="How every piece is drawn." />
            <ThemeRow busy={busy} onChoose={choose} />
            <AccentRow busy={busy} onChoose={choose} />
          </>
        )}
        {step === "comfort" && (
          <>
            <LookChoiceRow choice="textSize" busy={busy} onChange={setLook} />
            <LookChoiceRow choice="density" busy={busy} onChange={setLook} />
            <MotionRow motion={state.look.motion} reduced={reducedMotion} busy={busy} onChange={(on) => setLook("motion", on ? "reduce" : "full")} />
            <TitleBarRow
              titleBar={state.look.titleBar}
              busy={busy}
              restart={false}
              onChange={(on) => setLook("titleBar", on ? "system" : "own")}
            />
          </>
        )}
        {step === "updates" && (
          <>
            <UpdateCheckRow
              label="Check when the app opens"
              checked={updates?.checkAtLaunch ?? false}
              available={updates?.available ?? false}
              busy={busy}
              onChange={(allowed) =>
                void run(async () => {
                  await unwrap(commands.setUpdateCheck(allowed));
                  setUpdates(await unwrap(commands.updateState()));
                })
              }
            />
            <p className={styles.hint}>
              Off, Freeorbit makes no connection of its own. You can check for an update by hand in Settings, Updates.
            </p>
          </>
        )}
        {step === "assistant" && (
          <>
            <InfoList label="The assistant">
              <InfoRow title="It is off" detail="Nothing is downloaded, and no service is connected." trailing={<Pill>Off</Pill>} />
              <InfoRow title="Everything works without it" detail="Every plugin and every step can be done by hand." />
              <InfoRow
                title="Turn it on later"
                detail="In Settings, Assistant: a model on this computer, on another one, or a cloud one you choose."
              />
            </InfoList>
            {restartWaits && <p className={styles.hint}>You chose your system's title bar. It shows once the app opens again.</p>}
          </>
        )}
        <div className={styles.actions}>
          {!last && (
            <Button variant="primary" disabled={busy} onClick={() => void go(STEPS[index + 1]!)}>
              Next
            </Button>
          )}
          {last && restartWaits && (
            <>
              <Button variant="primary" disabled={busy} onClick={() => void finish(true)}>
                Finish and restart
              </Button>
              <Button disabled={busy} onClick={() => void finish(false)}>
                Finish, restart later
              </Button>
            </>
          )}
          {last && !restartWaits && (
            <Button variant="primary" disabled={busy} onClick={() => void finish(false)}>
              Finish
            </Button>
          )}
          {index > 0 && (
            <Button variant="quiet" disabled={busy} onClick={() => void go(STEPS[index - 1]!)}>
              Back
            </Button>
          )}
          {!last && (
            <Button variant="text" size="small" className={styles.skip} disabled={busy} onClick={() => void finish(false)}>
              Skip setup
            </Button>
          )}
        </div>
        <ErrorLine text={error} />
      </div>
    </div>
  );
}
