import { useEffect, useState } from "react";

import { commands, type Due, errorText, type RequestView, type SentBy, unwrap, useAction } from "@freeorbit/plugin-client";
import { Button, DateField, ErrorLine, Panel, Radio } from "@freeorbit/ui-kit";

import { today } from "../../../text/today.ts";
import { dueLine, WAY_LABEL } from "./sendLines.ts";
import styles from "../Requests.module.css";
import stepStyles from "./Send.module.css";
import { blanksIn, blanksLine } from "../letter/letterLines.ts";

/** "Did you send it?": the day, the way where the company has more than one, the due date, and Mark sent (DR-08). */
export function SentOn({
  view,
  by,
  onBy,
  onBack,
  onSent,
}: {
  view: RequestView;
  by: SentBy;
  onBy: (way: SentBy) => void;
  onBack: () => void;
  onSent: (next: RequestView) => void;
}) {
  const [sentOn, setSentOn] = useState(today());
  const [due, setDue] = useState<Due | null>(null);
  const { busy, error, setError, run } = useAction();

  useEffect(() => {
    let gone = false;
    unwrap(commands.downlinkDuePreview(view.id, sentOn, by))
      .then((next) => {
        if (!gone) setDue(next);
      })
      .catch((err) => {
        if (!gone) setError(errorText(err));
      });
    return () => {
      gone = true;
    };
  }, [view.id, sentOn, by]);

  async function markSent() {
    await run(async () => {
      onSent(await unwrap(commands.downlinkMarkSent(view.id, sentOn, by, today())));
    });
  }

  return (
    <Panel inner className={styles.sendBox}>
      <div className={stepStyles.sendTitle}>Did you send it?</div>
      <div className={styles.formRow}>
        <label htmlFor="sent-on" className={styles.formLabel}>
          Sent on:
        </label>
        <div className={styles.formField}>
          <DateField
            id="sent-on"
            value={sentOn}
            max={today()}
            onChange={(day) => setSentOn(day)}
          />
          {view.ways.length > 1 && (
            <div className={stepStyles.sentBy} role="radiogroup" aria-label="How you sent it">
              {view.ways.map((way) => (
                <label key={way}>
                  <Radio name="sent-by" checked={by === way} onChange={() => onBy(way)} />
                  {WAY_LABEL[way]}
                </label>
              ))}
            </div>
          )}
          <p className={styles.muted}>{dueLine(view.law === null, due, by, sentOn === today())}</p>
        </div>
      </div>
      <div className={stepStyles.sendActions}>
        <Button variant="primary" disabled={busy} onClick={() => void markSent()}>
          Mark sent
        </Button>
        {/* A template blank still in the letter is named before Mark sent (DR-07). */}
        <span className={styles.muted}>
          {blanksIn(view.letter, view.blankWords).length > 0
            ? blanksLine(blanksIn(view.letter, view.blankWords))
            : "The letter is kept as it is now."}
        </span>
        <Button className={styles.pushRight} disabled={busy} onClick={onBack}>
          Back
        </Button>
      </div>
      <ErrorLine text={error} />
    </Panel>
  );
}
