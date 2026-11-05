import { useState } from "react";

import { commands, type RequestView, unwrap, useAction } from "@freeorbit/plugin-client";
import { Button, ErrorLine, Icon } from "@freeorbit/ui-kit";

import { today } from "../../today.ts";
import { proofLines } from "./dueLines.ts";
import { ProofBox } from "./ProofBox.tsx";
import { ReplyBox } from "./ReplyBox.tsx";
import styles from "../Requests.module.css";

/**
 * Waiting on proof of who you are: "I sent proof" beside "This asks for too
 * much" (dr-requests-id), and the reply open in full (dr-requests-id-reply) (DR-11).
 */
export function IdBox({ view, onView }: { view: RequestView; onView: (next: RequestView) => void }) {
  const [replyOpen, setReplyOpen] = useState(false);
  const { busy, error, run } = useAction();
  const lines = proofLines(view.periods);

  async function mark(kind: "proof-sent" | "id-reply-sent", on: string) {
    await run(async () => {
      onView(await unwrap(commands.downlinkMark(view.id, { kind, on, note: "", value: null, ticks: [] }, today())));
    });
  }

  const reply = (
    <ReplyBox
      view={view}
      open={replyOpen}
      busy={busy}
      run={run}
      onOpen={() => setReplyOpen(true)}
      onMarkSent={() => void mark("id-reply-sent", today())}
    />
  );

  return (
    <div className={styles.idBox}>
      <div className={styles.pausedNote}>
        <Icon name="paused" size="medium" />
        <span>{lines.paused}</span>
      </div>
      {replyOpen ? (
        <>
          <div className={styles.buttons}>
            <Button disabled={busy} onClick={() => setReplyOpen(false)}>
              I sent proof
            </Button>
            <span className={styles.muted}>{lines.then}</span>
          </div>
          {reply}
        </>
      ) : (
        <div className={styles.cols}>
          <ProofBox view={view} busy={busy} onMark={(on) => void mark("proof-sent", on)} />
          {reply}
        </div>
      )}
      <p className={styles.faint}>Downlink never asks for, keeps, or attaches an ID document.</p>
      <ErrorLine text={error} />
    </div>
  );
}
