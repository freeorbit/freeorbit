import { useEffect, useState } from "react";

import { commands, type RequestView, unwrap } from "@freeorbit/plugin-client";
import { Button } from "@freeorbit/ui-kit";

import { mediumDate } from "../../companyLines.ts";
import { today } from "../../today.ts";
import styles from "../Requests.module.css";

/** "I sent proof": the day it went, the due date it gives, and Mark proof sent (dr-requests-id, DR-11). */
export function ProofBox({
  view,
  asked,
  busy,
  onMark,
}: {
  view: RequestView;
  /** The day they asked for proof; proof cannot be dated before it. */
  asked: string | null;
  busy: boolean;
  onMark: (on: string) => void;
}) {
  const [proofOn, setProofOn] = useState(today());
  const [thenDue, setThenDue] = useState<string | null>(null);

  // The clock starts again from the proof's day, by the same rule as a letter by email.
  useEffect(() => {
    let gone = false;
    void unwrap(commands.downlinkDuePreview(view.id, proofOn, "email"))
      .then((due) => {
        if (!gone) setThenDue(due?.due ?? null);
      })
      .catch(() => {
        // The preview is a help, so a failed one shows nothing; marking still reports its own error.
        if (!gone) setThenDue(null);
      });
    return () => {
      gone = true;
    };
  }, [view.id, proofOn]);

  return (
    <div className={styles.box}>
      <div className={styles.boxTitle}>I sent proof</div>
      <div className={styles.inlineField}>
        <label htmlFor="proof-on">On:</label>
        <input
          id="proof-on"
          type="date"
          className={styles.input}
          value={proofOn}
          min={asked ?? view.sentOn ?? undefined}
          max={today()}
          onChange={(event) => event.target.value && setProofOn(event.target.value)}
        />
      </div>
      {thenDue && <p className={styles.muted}>Then it is due {mediumDate(thenDue)}.</p>}
      <div className={styles.buttons}>
        <Button variant="primary" disabled={busy} onClick={() => onMark(proofOn)}>
          Mark proof sent
        </Button>
      </div>
    </div>
  );
}
