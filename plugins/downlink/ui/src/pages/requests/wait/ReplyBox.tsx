import { useState } from "react";

import { openMailDraft, type RequestView } from "@freeorbit/plugin-client";
import { Button, Icon } from "@freeorbit/ui-kit";

import { dayMonth } from "../../dates.ts";
import { today } from "../../today.ts";
import { copyText } from "../copy.ts";
import { mailDraft } from "../mailDraft.ts";
import styles from "../Requests.module.css";

/** "This asks for too much": the reply, folded or open, with copy, draft, and Mark reply sent (dr-requests-id-reply, DR-11). */
export function ReplyBox({
  view,
  open,
  busy,
  run,
  asked,
  replied,
  onOpen,
  onMarkSent,
}: {
  view: RequestView;
  open: boolean;
  busy: boolean;
  run: (work: () => Promise<unknown>) => Promise<boolean>;
  /** The day they asked for proof, the earliest the reply can be dated. */
  asked: string | null;
  /** The day the reply to this request for proof was marked sent, if it was. */
  replied: string | null;
  onOpen: () => void;
  onMarkSent: (on: string) => void;
}) {
  const [note, setNote] = useState<string | null>(null);
  const [sentOn, setSentOn] = useState(today());
  const email = view.company.contact.email;

  return (
    <div className={styles.box}>
      <div className={styles.boxTitle}>This asks for too much</div>
      <p className={styles.muted}>
        A passport is rarely needed for an online account. Downlink can write a reply that offers a reply from your
        account's address instead.
      </p>
      {open ? (
        <>
          <pre className={styles.sentLetter}>{view.idReply}</pre>
          <div className={styles.buttons}>
            <Button
              disabled={busy}
              onClick={() =>
                void run(async () => {
                  setNote(
                    (await copyText(view.idReply))
                      ? "The reply is copied."
                      : "Downlink could not copy the reply. Select it above and copy it yourself.",
                  );
                })
              }
            >
              Copy the reply
            </Button>
            {email && (
              <Button
                disabled={busy}
                onClick={() =>
                  void run(async () => {
                    const { address, bodyLeftOut } = mailDraft(email, "Proof of identity for my data request", view.idReply);
                    const copied = bodyLeftOut && (await copyText(view.idReply));
                    await openMailDraft(address);
                    setNote(
                      !bodyLeftOut
                        ? "The draft is open in your mail app. Nothing is sent until you send it there."
                        : copied
                          ? "The reply is too long for a mail draft, so the draft has the subject only. It is copied: paste it in."
                          : "The reply is too long for a mail draft, so the draft has the subject only. Select it above and copy it yourself.",
                    );
                  })
                }
              >
                <Icon name="mailDraft" />
                Open as a draft
              </Button>
            )}
            {!replied && (
              <span className={styles.inlineField}>
                <label htmlFor="reply-on">On:</label>
                <input
                  id="reply-on"
                  type="date"
                  className={styles.input}
                  value={sentOn}
                  min={asked ?? view.sentOn ?? undefined}
                  max={today()}
                  onChange={(event) => event.target.value && setSentOn(event.target.value)}
                />
              </span>
            )}
            {!replied && (
              <Button variant="primary" disabled={busy} onClick={() => onMarkSent(sentOn)}>
                Mark reply sent
              </Button>
            )}
          </div>
          <p className={styles.muted}>
            {replied
              ? `Reply marked sent ${dayMonth(replied)}. The deadline stays paused.`
              : "Marking it sent adds it to the progress, with this date. The deadline stays paused."}
          </p>
        </>
      ) : (
        <div className={styles.buttons}>
          <Button disabled={busy} onClick={onOpen}>
            Write that reply
          </Button>
        </div>
      )}
      {note && (
        <p className={styles.note} role="status">
          {note}
        </p>
      )}
    </div>
  );
}
