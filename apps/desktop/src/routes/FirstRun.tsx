import { useNavigate } from "@tanstack/react-router";
import { useState } from "react";

import { commands, unwrap } from "@dealphabet/plugin-client";
import { Button, InfoList, InfoRow, PageHeader, Pill } from "@dealphabet/ui-kit";

import { useAppState } from "../appState.tsx";
import styles from "./FirstRun.module.css";

// app-privacy. APP-01: the promise is a statement, not an account. APP-02: the
// next screen is the catalog, with no model or provider question on the way.
// Read again from Settings opens this same screen and returns there.
export function FirstRun() {
  const { state, setState } = useAppState();
  const navigate = useNavigate();
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const again = state.privacyAccepted;

  async function continueOn() {
    setBusy(true);
    setError(null);
    try {
      if (!again) setState(await unwrap(commands.acceptPrivacy()));
      await navigate({ to: again ? "/settings" : "/catalog" });
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
      setBusy(false);
    }
  }

  return (
    <div className={styles.page}>
      <div className={styles.brand}>Dealphabet</div>
      <div className={styles.body}>
        <PageHeader
          eyebrow="Before you start"
          title="Your data stays on this computer"
          lead="Dealphabet helps you leave a service, one plugin at a time. Here is what it does with your data. Nothing here asks for an account or a download."
        />
        <InfoList label="Privacy promise">
          <InfoRow
            title="Stays on this computer"
            detail="Your checklists and mail details are saved here, in a folder you can change."
            trailing={<Pill tone="accent">Local</Pill>}
          />
          <InfoRow
            title="Leaves only when you say so"
            detail="A message you send, or a cloud assistant you turn on yourself."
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
            {again ? "Back to settings" : "Continue to the catalog"}
          </Button>
          {!again && <span className={styles.hint}>You can read this again in Settings.</span>}
        </div>
        {error && (
          <p role="alert" className={styles.error}>
            {error}
          </p>
        )}
      </div>
    </div>
  );
}
