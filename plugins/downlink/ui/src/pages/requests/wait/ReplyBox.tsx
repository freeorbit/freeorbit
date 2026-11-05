import { useState } from "react";

import { openMailDraft, type RequestView } from "@freeorbit/plugin-client";
import { Button } from "@freeorbit/ui-kit";

import { mailDraft } from "../mailDraft.ts";
import styles from "../Requests.module.css";

/** "This asks for too much": the reply, folded or open, with copy, draft, and Mark reply sent (dr-requests-id-reply, DR-11). */
export function ReplyBox({
  view,
  open,
  busy,
  run,
  onOpen,
  onMarkSent,
}: {
  view: RequestView;
  open: boolean;
  busy: boolean;
  run: (work: () => Promise<unknown>) => Promise<boolean>;
  onOpen: () => void;
  onMarkSent: () => void;
}) {
  const [note, setNote] = useState<string | null>(null);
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
                  await navigator.clipboard.writeText(view.idReply);
                  setNote("The reply is copied.");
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
                    if (bodyLeftOut) await navigator.clipboard.writeText(view.idReply);
                    await openMailDraft(address);
                    setNote("The draft is open in your mail app. Nothing is sent until you send it there.");
                  })
                }
              >
                Open as a draft
              </Button>
            )}
            <Button variant="primary" disabled={busy} onClick={onMarkSent}>
              Mark reply sent
            </Button>
          </div>
          <p className={styles.muted}>Marking it sent adds it to the progress, with today's date. The deadline stays paused.</p>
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
