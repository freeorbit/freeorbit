import { useState } from "react";

import { commands, type RequestView, unwrap, useAction } from "@freeorbit/plugin-client";
import { Button, ErrorLine, Icon, Inset } from "@freeorbit/ui-kit";

import { today } from "../../../text/today.ts";
import { proofLines } from "./dueLines.ts";
import { MarkForm } from "./MarkForm.tsx";
import { ProofBox } from "./ProofBox.tsx";
import { ReplyBox } from "./ReplyBox.tsx";
import styles from "../Requests.module.css";
import stepStyles from "./Wait.module.css";

/** The day of the latest request for proof, which proof and a reply cannot come before (E2E-005). */
export function pausedOn(view: RequestView): string | null {
  const days = view.events.filter((event) => event.kind === "id-asked").map((event) => event.on);
  return days.length ? days.reduce((a, b) => (a > b ? a : b)) : (view.sentOn ?? null);
}

/**
 * Waiting on proof of who you are: "I sent proof" beside "This asks for too
 * much" (dr-requests-id), and the reply open in full (dr-requests-id-reply) (DR-11).
 */
export function IdBox({ view, onView }: { view: RequestView; onView: (next: RequestView) => void }) {
  const [replyOpen, setReplyOpen] = useState(false);
  const { busy, error, run } = useAction();
  const lines = proofLines(view.periods);
  const asked = pausedOn(view);
  // A reply about the latest request for proof is marked once (E2E-006).
  const replied = view.events.find((event) => event.kind === "id-reply-sent" && asked != null && event.on >= asked)?.on ?? null;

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
      asked={asked}
      replied={replied}
      onMarkSent={(on) => void mark("id-reply-sent", on)}
    />
  );

  return (
    <div className={stepStyles.idBox}>
      <Inset className={stepStyles.pausedNote}>
        <Icon name="paused" size="medium" />
        <span>{lines.paused}</span>
      </Inset>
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
          <ProofBox view={view} asked={asked} busy={busy} onMark={(on) => void mark("proof-sent", on)} />
          {reply}
        </div>
      )}
      <ErrorLine text={error} />
      {/* A company may ask for proof again before any came (DS-DR-9 T16, E2E-011). */}
      <MarkForm view={view} onView={onView} kinds={["id-asked"]} />
      <p className={styles.faint}>Downlink never asks for, keeps, or attaches an ID document.</p>
    </div>
  );
}
