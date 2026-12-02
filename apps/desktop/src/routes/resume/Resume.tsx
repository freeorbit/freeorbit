import { Link, useNavigate } from "@tanstack/react-router";

import { commands, unwrap, useAction, type JourneyPlace, type PausedJourney } from "@freeorbit/plugin-client";
import { Button, ErrorLine, linkClass, PageHeader, SectionLabel } from "@freeorbit/ui-kit";

import { useAppState } from "../../app/appState.tsx";
import { findPlugin } from "../../plugins.ts";
import { dismissResumeOffer, journeyRoute } from "../../app/resumeOffer.ts";
import styles from "./Resume.module.css";
import { settingsLink } from "../settings/sections.ts";

// APP-11. Shown at launch when a journey is in progress. Not now leaves it
// for the next launch. Resume opens the same plugin, part, and item. The last
// used journey is offered; any other is listed (APP-11.4). A plugin that is
// off is turned on first, and one waiting on a new line is approved in the
// catalog (APP-11.5). The line under the buttons says where Settings stops the
// question (APP-11.7).
export function Resume() {
  const { paused, refresh } = useAppState();
  const navigate = useNavigate();
  const { busy, error, run } = useAction();
  const [first, ...others] = paused;

  function notNow() {
    dismissResumeOffer();
    void navigate({ to: "/catalog" });
  }

  async function open(place: JourneyPlace, turnOn: boolean) {
    const ok = await run(async () => {
      if (turnOn) await unwrap(commands.setPluginEnabled(place.pluginId, true));
      await unwrap(commands.resumeJobs(place.pluginId));
    });
    if (!ok) return;
    if (turnOn) await refresh();
    void navigate(journeyRoute(place));
  }

  return (
    <div>
      <PageHeader path={[{ label: "Continue" }]} title="Continue your move?" lead={first ? where(first.place) : "There is no move to continue."} />
      {first?.state === "off" && (
        <p className={styles.note}>{pluginName(first.place)} is turned off. Your data is kept. Turn it on to carry on.</p>
      )}
      {first?.state === "waiting" && (
        <p className={styles.note}>
          {pluginName(first.place)} was updated and asks for something new. Review it in the catalog to turn it on.
        </p>
      )}
      <div className={styles.actions}>
        {first?.state === "waiting" ? (
          <Button variant="primary" onClick={() => void navigate({ to: "/catalog" })}>
            Review in the catalog
          </Button>
        ) : (
          <Button variant="primary" onClick={() => first && void open(first.place, first.state === "off")} disabled={!first || busy}>
            {first?.state === "off" ? "Turn on and resume" : "Resume"}
          </Button>
        )}
        <Button onClick={notNow}>Not now</Button>
      </div>
      <p className={styles.skip}>
        To skip this question, choose in{" "}
        <Link {...settingsLink("general")} className={linkClass("accent")}>
          Settings
        </Link>
        .
      </p>
      {others.length > 0 && (
        <div className={styles.others}>
          <SectionLabel flush>Also paused</SectionLabel>
          {others.map((journey) => (
            <Other key={journey.place.pluginId} journey={journey} busy={busy} onOpen={(place) => void open(place, false)} />
          ))}
        </div>
      )}
      <ErrorLine text={error} className={styles.error} />
    </div>
  );
}

/** The paused plugin's name, or a plain stand-in for one this build does not ship. */
function pluginName(place: JourneyPlace): string {
  return findPlugin(place.pluginId)?.name ?? "this plugin";
}

/** Where a journey was left, in one sentence. */
function where(place: JourneyPlace): string {
  const part = findPlugin(place.pluginId)?.parts.find((item) => item.id === place.part);
  const name = pluginName(place);
  if (!place.part) return `You left ${name} on the overview.`;
  return `You left ${name} on ${part?.label ?? place.part}${place.item ? `, at ${place.item}` : ""}.`;
}

/** One other paused journey: where it was left, and Resume when its plugin is on. */
function Other({ journey, busy, onOpen }: { journey: PausedJourney; busy: boolean; onOpen: (place: JourneyPlace) => void }) {
  const state =
    journey.state === "off" ? " It is turned off." : journey.state === "waiting" ? " It waits for you to review an update." : "";
  return (
    <div className={styles.other}>
      <span>
        {where(journey.place)}
        {state}
      </span>
      {journey.state === "on" && (
        <Button variant="text" size="small" onClick={() => onOpen(journey.place)} disabled={busy}>
          Resume this instead
        </Button>
      )}
    </div>
  );
}
