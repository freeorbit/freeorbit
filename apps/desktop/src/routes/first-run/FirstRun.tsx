import { useNavigate } from "@tanstack/react-router";
import { useState } from "react";

import { commands, unwrap, useAction } from "@freeorbit/plugin-client";
import { Button, ErrorLine, InfoList, InfoRow, PageHeader, Pill } from "@freeorbit/ui-kit";

import { useAppState } from "../../app/appState.tsx";
import { RestoreDialog } from "../../parts/DataDialogs.tsx";
import { AppLogo } from "../../shell/AppLogo.tsx";
import styles from "./FirstRun.module.css";
import { settingsLink } from "../settings/sections.ts";

// app-privacy. APP-01: the promise is a statement, not an account. APP-02 and
// APP-46: the setup comes next, then the catalog, with no model or provider
// question on the way.
// Read again from Settings opens this same screen and returns there. APP-21:
// a fresh install can restore from here.
export function FirstRun() {
  const { state, setState } = useAppState();
  const navigate = useNavigate();
  const { busy, error, run } = useAction();
  const [restoring, setRestoring] = useState(false);
  const again = state.privacyAccepted;

  async function continueOn() {
    await run(async () => {
      if (!again) setState(await unwrap(commands.acceptPrivacy()));
      await navigate(again ? settingsLink("general") : { to: "/setup" });
    });
  }

  return (
    <div className={styles.page}>
      <div className={styles.brand} data-tauri-drag-region="deep">
        <AppLogo size={24} />
        Freeorbit
      </div>
      <div className={styles.body}>
        <PageHeader
          eyebrow="Before you start"
          title="Your data stays on this computer"
          lead="Freeorbit helps you leave a service, one plugin at a time. Here is what it does with your data. Nothing here asks for an account or a download."
        />
        <InfoList label="Privacy promise">
          <InfoRow
            title="Stays on this computer"
            detail="What each plugin saves stays here, in a folder you can change."
            trailing={<Pill tone="accent">Local</Pill>}
          />
          <InfoRow
            title="Leaves only when you say so"
            detail="What you choose to send, or a cloud assistant you turn on yourself."
            trailing={<Pill>Your choice</Pill>}
          />
          <InfoRow
            title="No tracking"
            detail="The app does not report what you do."
            trailing={<Pill>Off</Pill>}
          />
          <InfoRow
            title="No AI needed"
            detail="Every plugin works without the assistant. You can turn it on later in Settings."
            trailing={<Pill>Off</Pill>}
          />
        </InfoList>
        <div className={styles.actions}>
          <Button variant="primary" onClick={continueOn} disabled={busy}>
            {again ? "Back to settings" : "Continue"}
          </Button>
          {!again && <span className={styles.hint}>You can read this again in Settings.</span>}
          {!again && (
            <Button variant="text" size="small" onClick={() => setRestoring(true)}>
              Restore from a backup
            </Button>
          )}
        </div>
        <ErrorLine text={error} />
      </div>
      {restoring && <RestoreDialog fresh onCancel={() => setRestoring(false)} />}
    </div>
  );
}
