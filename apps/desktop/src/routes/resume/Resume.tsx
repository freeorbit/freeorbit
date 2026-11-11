import { useNavigate } from "@tanstack/react-router";

import { commands, unwrap, useAction } from "@freeorbit/plugin-client";
import { Button, ErrorLine, PageHeader } from "@freeorbit/ui-kit";

import { useAppState } from "../../app/appState.tsx";
import { findPlugin } from "../../plugins.ts";
import { dismissResumeOffer } from "../../app/resumeOffer.ts";
import styles from "./Resume.module.css";

// APP-11. Shown at launch when a journey is in progress. Not now leaves it
// for the next launch. Resume opens the same plugin, part, and item.
export function Resume() {
  const { place } = useAppState();
  const navigate = useNavigate();
  const plugin = place ? findPlugin(place.pluginId) : undefined;
  const part = plugin?.parts.find((item) => item.id === place?.part);
  const { busy, error, run } = useAction();

  function notNow() {
    dismissResumeOffer();
    void navigate({ to: "/catalog" });
  }

  async function resume() {
    if (!place) return;
    if (!(await run(() => unwrap(commands.resumeJobs(place.pluginId))))) return;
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
    <div>
      <PageHeader path={[{ label: "Continue" }]} title="Continue your move?" lead={where} />
      <div className={styles.actions}>
        <Button variant="primary" onClick={() => void resume()} disabled={!place || busy}>
          Resume
        </Button>
        <Button onClick={notNow}>Not now</Button>
      </div>
      <ErrorLine text={error} className={styles.error} />
    </div>
  );
}
