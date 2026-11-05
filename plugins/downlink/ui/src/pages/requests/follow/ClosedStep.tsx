import { useEffect, useState } from "react";

import { commands, type RequestView, unwrap, useAction } from "@freeorbit/plugin-client";
import { Button, ErrorLine, Icon } from "@freeorbit/ui-kit";

import { mediumDate } from "../../companyLines.ts";
import { today } from "../../today.ts";
import { Timeline } from "../wait/Timeline.tsx";
import requestStyles from "../Requests.module.css";
import styles from "./Follow.module.css";

/**
 * A closed request (dr-requests-closed, DR-14, DR-15): its history, the day
 * to check again after a deletion, and Reopen. Remove arrives with chunk 32.
 */
export function ClosedStep({
  view,
  onView,
  onAsked,
}: {
  view: RequestView;
  onView: (next: RequestView) => void;
  /** "Ask for a copy now" started a new request, which the list opens. */
  onAsked: (next: RequestView) => void;
}) {
  const [changing, setChanging] = useState(false);
  const [picked, setPicked] = useState(view.follow.checkOn ?? "");
  const { busy, error, run } = useAction();
  const { closed, checkOn, erasure } = view.follow;
  const name = view.company.name;
  const done = closed?.outcome === "done";
  // The six months are the backend's rule, so the words ask it rather than work it out again.
  const [usual, setUsual] = useState<string | null>(null);
  useEffect(() => {
    if (closed) void commands.downlinkDefaultCheck(closed.on).then(setUsual);
  }, [closed?.on]);

  async function setCheck(day: string | null) {
    await run(async () => {
      onView(await unwrap(commands.downlinkSetCheck(view.id, day, today())));
      setChanging(false);
    });
  }

  const sixMonths = checkOn !== null && checkOn === usual;
  return (
    <div className={requestStyles.panelBody}>
      <Timeline view={view} />
      {done && erasure && (
        <div className={styles.checkBox}>
          <div className={styles.checkHead}>
            <Icon name="calendar" size="medium" />
            <span>{checkOn ? `Check again on ${mediumDate(checkOn)}` : "No check is set"}</span>
            <button type="button" className={`${requestStyles.link} ${requestStyles.pushRight}`} disabled={busy} onClick={() => setChanging(!changing)}>
              {checkOn ? "Change" : "Set a day"}
            </button>
            {checkOn && (
              <button type="button" className={requestStyles.link} disabled={busy} onClick={() => void setCheck(null)}>
                Drop it
              </button>
            )}
          </div>
          {changing && (
            <div className={styles.checkRow}>
              <input
                type="date"
                aria-label="The day to check again"
                className={requestStyles.input}
                min={today()}
                value={picked}
                onChange={(event) => setPicked(event.target.value)}
              />
              <Button disabled={busy || !picked} onClick={() => void setCheck(picked)}>
                Save
              </Button>
            </div>
          )}
          <p className={styles.small}>
            {checkOn
              ? `${sixMonths ? "Six months after the deletion. " : ""}On that day the overview lists it, and you can ask ${name} for a copy to see what they still hold. Downlink does not notify you while the app is closed.`
              : `Pick a day to ask ${name} what it still holds. The overview lists it from that day.`}
          </p>
          <p className={styles.faint}>Some data may stay by law, so an answer that still holds some is not always wrong.</p>
          <div>
            <Button disabled={busy} onClick={() => void run(async () => onAsked(await unwrap(commands.downlinkCheckAgain(view.id, today()))))}>
              Ask for a copy now
            </Button>
          </div>
        </div>
      )}
      <div className={styles.foot}>
        <span className={styles.faint}>The history stays until you remove it.</span>
        <Button disabled={busy} onClick={() => void run(async () => onView(await unwrap(commands.downlinkReopen(view.id, today()))))}>
          Reopen
        </Button>
      </div>
      <ErrorLine text={error} />
    </div>
  );
}
