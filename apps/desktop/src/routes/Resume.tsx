import { useState } from "react";
import { useNavigate } from "@tanstack/react-router";

import { commands, errorText, unwrap } from "@dealphabet/plugin-client";
import { Button, PageHeader } from "@dealphabet/ui-kit";

import { useAppState } from "../appState.tsx";
import { findPlugin } from "../plugins.ts";
import { dismissResumeOffer } from "../resumeOffer.ts";
import styles from "./Resume.module.css";

// APP-11. Shown at launch when a journey is in progress. Not now leaves it
// for the next launch. Resume opens the same plugin, part, and item.
export function Resume() {
  const { place } = useAppState();
  const navigate = useNavigate();
  const plugin = place ? findPlugin(place.pluginId) : undefined;
  const part = plugin?.parts.find((item) => item.id === place?.part);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  function notNow() {
    dismissResumeOffer();
    void navigate({ to: "/catalog" });
  }

  async function resume() {
    if (!place) return;
    setBusy(true);
    setError(null);
    try {
      await unwrap(commands.resumeJobs(place.pluginId));
    } catch (err) {
      setError(errorText(err));
      setBusy(false);
      return;
    }
    if (place.part) {
      void navigate({
        to: "/plugins/$pluginId/$part",
        params: { pluginId: place.pluginId, part: place.part },
      });
      return;
    }
    void navigate({ to: "/plugins/$pluginId", params: { pluginId: place.pluginId } });
  }

  const where = !place
    ? "There is no move to continue."
    : place.part
      ? `You left ${plugin?.name ?? "this plugin"} on ${part?.label ?? place.part}${
          place.item ? `, at ${place.item}` : ""
        }.`
      : `You left ${plugin?.name ?? "this plugin"} on the overview.`;

  return (
    <div className={styles.page}>
      <PageHeader path={[{ label: "Continue" }]} title="Continue your move?" lead={where} />
      <div className={styles.actions}>
        <Button variant="primary" onClick={() => void resume()} disabled={!place || busy}>
          Resume
        </Button>
        <Button onClick={notNow}>Not now</Button>
      </div>
      {error && (
        <p role="alert" className={styles.error}>
          {error}
        </p>
      )}
    </div>
  );
}
