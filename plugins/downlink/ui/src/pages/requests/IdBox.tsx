import { useEffect, useState } from "react";

import { commands, openMailDraft, type RequestView, unwrap, useAction } from "@freeorbit/plugin-client";
import { Button, ErrorLine } from "@freeorbit/ui-kit";

import { mediumDate } from "../companyLines.ts";
import { today } from "../today.ts";
import { mailDraft } from "./mailDraft.ts";
import styles from "./Requests.module.css";

/**
 * Waiting on proof of who you are: "I sent proof" beside "This asks for too
 * much" (dr-requests-id), and the reply open in full (dr-requests-id-reply) (DR-11).
 */
export function IdBox({ view, onView }: { view: RequestView; onView: (next: RequestView) => void }) {
  const [proofOn, setProofOn] = useState(today());
  const [thenDue, setThenDue] = useState<string | null>(null);
  const [replyOpen, setReplyOpen] = useState(false);
  const [note, setNote] = useState<string | null>(null);
  const { busy, error, run } = useAction();
  const email = view.company.contact.email;

  // The clock starts again from the proof's day, by the same rule as a letter by email.
  useEffect(() => {
    let gone = false;
    void unwrap(commands.downlinkDuePreview(view.id, proofOn, "email"))
      .then((due) => {
        if (!gone) setThenDue(due?.due ?? null);
      })
      .catch(() => {
        if (!gone) setThenDue(null);
      });
    return () => {
      gone = true;
    };
  }, [view.id, proofOn]);

  async function mark(kind: "proof-sent" | "id-reply-sent", on: string) {
    await run(async () => {
      onView(await unwrap(commands.downlinkMark(view.id, { kind, on, note: "", value: null, ticks: [] }, today())));
    });
  }

  const proof = (
    <div className={styles.box}>
      <div className={styles.boxTitle}>I sent proof</div>
      <div className={styles.inlineField}>
        <label htmlFor="proof-on">On:</label>
        <input id="proof-on" type="date" className={styles.input} value={proofOn} min={view.sentOn ?? undefined} max={today()} onChange={(event) => event.target.value && setProofOn(event.target.value)} />
      </div>
      {thenDue && <p className={styles.muted}>Then it is due {mediumDate(thenDue)}.</p>}
      <div className={styles.buttons}>
        <Button variant="primary" disabled={busy} onClick={() => void mark("proof-sent", proofOn)}>
          Mark proof sent
        </Button>
      </div>
    </div>
  );

  const tooMuch = (
    <div className={styles.box}>
      <div className={styles.boxTitle}>This asks for too much</div>
      <p className={styles.muted}>
        A passport is rarely needed for an online account. Downlink can write a reply that offers a reply from your
        account's address instead.
      </p>
      {replyOpen ? (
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
            <Button variant="primary" disabled={busy} onClick={() => void mark("id-reply-sent", today())}>
              Mark reply sent
            </Button>
          </div>
          <p className={styles.muted}>Marking it sent adds it to the progress, with today's date. The deadline stays paused.</p>
        </>
      ) : (
        <div className={styles.buttons}>
          <Button disabled={busy} onClick={() => setReplyOpen(true)}>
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

  return (
    <div className={styles.idBox}>
      <p className={styles.inset}>The deadline is paused. It starts again, one month, from the day you send proof.</p>
      {replyOpen ? (
        <>
          <div className={styles.buttons}>
            <Button disabled={busy} onClick={() => setReplyOpen(false)}>
              I sent proof
            </Button>
            <span className={styles.muted}>Then it is due one month from that day.</span>
          </div>
          {tooMuch}
        </>
      ) : (
        <div className={styles.cols}>
          {proof}
          {tooMuch}
        </div>
      )}
      <p className={styles.faint}>Downlink never asks for, keeps, or attaches an ID document.</p>
      <ErrorLine text={error} />
    </div>
  );
}
