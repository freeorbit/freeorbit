import { useEffect, useState } from "react";

import { commands, type RequestView, unwrap, useAction } from "@freeorbit/plugin-client";
import { Button, DateField, ErrorLine, Panel } from "@freeorbit/ui-kit";

import { shortDate } from "../../../text/dates.ts";
import { today } from "../../../text/today.ts";
import styles from "../Requests.module.css";
import stepStyles from "./Wait.module.css";

/** "Change the dates": the day it went and the day they got it, with the due date it gives (dr-requests-dates). */
export function ChangeDates({
  view,
  onView,
  onClose,
}: {
  view: RequestView;
  onView: (next: RequestView) => void;
  onClose: () => void;
}) {
  const [sent, setSent] = useState(view.sentOn ?? today());
  const [received, setReceived] = useState(view.receivedOn ?? view.deadline?.received ?? sent);
  // A received day the user typed is kept; otherwise the law's rule works it out from the sent day.
  const [ownReceived, setOwnReceived] = useState(view.receivedOn != null);
  const [preview, setPreview] = useState<string | null>(null);
  const { busy, error, run } = useAction();
  // "Then it is due ..." only where nothing the company did moves the date: no ID pause, no extension.
  const plain = !view.events.some((event) => event.kind === "id-asked" || event.kind === "extended");

  useEffect(() => {
    if (!plain || !view.sentBy) return;
    let gone = false;
    // A typed received day starts the clock that day, as an email would.
    const from = ownReceived ? received : sent;
    const by = ownReceived ? "email" : view.sentBy;
    unwrap(commands.downlinkDuePreview(view.id, from, by))
      .then((due) => {
        if (!gone) setPreview(due ? `Then it is due ${shortDate(due.due)}.` : null);
      })
      .catch(() => {
        // The preview is a help, so a failed one shows nothing; Save still reports its own error.
        if (!gone) setPreview(null);
      });
    return () => {
      gone = true;
    };
  }, [plain, view.id, view.sentBy, sent, received, ownReceived]);

  async function save() {
    await run(async () => {
      onView(await unwrap(commands.downlinkSetDates(view.id, sent, ownReceived ? received : null, today())));
      onClose();
    });
  }

  return (
    <Panel inner className={styles.box}>
      <div className={styles.boxTitle}>Change the dates</div>
      <div className={styles.formRow}>
        <label htmlFor="dates-sent" className={styles.formLabel}>
          Sent on:
        </label>
        <DateField
          id="dates-sent"
          value={sent}
          max={today()}
          onChange={(day) => {
            setSent(day);
            if (!ownReceived) setReceived(day);
          }}
        />
      </div>
      <div className={styles.formRow}>
        <label htmlFor="dates-received" className={styles.formLabel}>
          They got it on:
        </label>
        <div className={styles.formField}>
          <DateField
            id="dates-received"
            value={received}
            min={sent}
            max={today()}
            onChange={(day) => {
              setReceived(day);
              setOwnReceived(true);
            }}
          />
          <p className={styles.muted}>The same day for email and web forms. For post, the day it arrived, if you know it.</p>
        </div>
      </div>
      {plain && preview && <p className={stepStyles.duePreview}>{preview}</p>}
      <div className={styles.buttons}>
        <Button variant="primary" disabled={busy} onClick={() => void save()}>
          Save
        </Button>
        <Button disabled={busy} onClick={onClose}>
          Cancel
        </Button>
      </div>
      <ErrorLine text={error} />
    </Panel>
  );
}
