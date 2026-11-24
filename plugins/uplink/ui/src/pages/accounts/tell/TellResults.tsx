import { useRef } from "react";

import { openPart, type Person, type Tell } from "@freeorbit/plugin-client";
import { Button, ConfirmDialog, ErrorLine, Pill, RefusedLine, Table, TableGap, useRowWindow } from "@freeorbit/ui-kit";

import { PLUGIN } from "../../../plugin.ts";
import { StepHelp } from "../../../parts/StepHelp.tsx";
import { tellPeople } from "./tellParts.ts";
import { retryLabel } from "./tellStatus.ts";
import styles from "./TellContacts.module.css";
import { counted } from "@freeorbit/ui-kit/format";

/** Asks before anything is sent, with who gets it and the one server it goes through. */
export function ConfirmSend({
  tell,
  to,
  subject,
  busy,
  onConfirm,
  onCancel,
}: {
  tell: Tell;
  /** Who it goes to: everyone picked and not yet sent (D-GM-180). */
  to: Person[];
  subject: string;
  busy: boolean;
  onConfirm: () => void;
  onCancel: () => void;
}) {
  const names = to.map((p) => p.name);
  const count = to.length;
  const people = counted(count, "person", "people");
  return (
    <ConfirmDialog
      title={`Send to ${people}?`}
      confirmLabel={`Send ${counted(count, "message", "messages")}`}
      cancelLabel="Back to the message"
      tone="primary"
      busy={busy}
      onConfirm={onConfirm}
      onCancel={onCancel}
    >
      <p>
        Each person gets their own message from {tell.newAddress}, with the subject "{subject}". A message cannot be taken
        back once it is sent.
      </p>
      <p className={styles.namesBox}>
        {names.slice(0, 4).join(", ")}
        {names.length > 4 ? `, and ${names.length - 4} more.` : "."}
      </p>
      <p className={styles.hint}>
        This app connects to {tell.server} to send, signed in for {tell.newAddress}. It connects to no other server for
        this.
      </p>
    </ConfirmDialog>
  );
}

/** Who was sent to and who failed, with a send to everyone left: those it failed for, and anyone picked since (D-GM-180). */
export function Results({
  tell,
  busy,
  error,
  loadError,
  confirming,
  onRetry,
  onBack,
  onConfirm,
  onCancel,
}: {
  tell: Tell;
  busy: boolean;
  /** A refused send's error (ERR-085). */
  error: string | null;
  /** A failed read's error, in its own line (ERR-086). */
  loadError: string | null;
  confirming: boolean;
  onRetry: () => void;
  onBack: () => void;
  onConfirm: () => void;
  onCancel: () => void;
}) {
  const { picked, sent, failed, pending: left } = tellPeople(tell);
  const rows = [...failed, ...sent];
  return (
    <div>
      <ErrorLine text={tell.problem} className={styles.error} />
      <ErrorLine text={error} className={styles.error} />
      <ErrorLine text={loadError} className={styles.error} />
      <StepHelp stepId="accounts.tell-sent" title="About telling your contacts">
        Messages that were sent stay sent. Retry sends to everyone picked who has not been sent to yet.
      </StepHelp>
      <section className={styles.results}>
        <div className={styles.listHead}>
          <span className={styles.resultsTitle}>
            {sent.length} of {picked.length} sent
          </span>
          {failed.length > 0 && <Pill tone="failed">{failed.length} failed</Pill>}
          <span className={styles.push}>
            {left.length > 0 && tell.needsSignIn && (
              <Button variant="primary" onClick={() => openPart(PLUGIN, "move")}>
                Go to Move
              </Button>
            )}
            {left.length > 0 && !tell.needsSignIn && (
              <Button variant="primary" disabled={busy} onClick={onRetry}>
                {retryLabel(failed.length, left.length)}
              </Button>
            )}
          </span>
        </div>
        {left.length > 0 && tell.needsSignIn && (
          <p className={styles.hint}>To retry, connect to your new mailbox on Move first, then come back.</p>
        )}
        <p className={styles.hint}>Sent from {tell.newAddress}, one message each.</p>
        <Table className={styles.tableWrap}>
            <thead>
              <tr>
                <th className={styles.colPerson}>Person</th>
                <th className={styles.colAddress}>Address</th>
                <th>Result</th>
              </tr>
            </thead>
            <ResultRows rows={rows} />
        </Table>
        <div className={styles.row}>
          <Button onClick={onBack}>Tell more people</Button>
          <span className={styles.hint}>People already told show as sent.</span>
        </div>
      </section>
      {confirming && (
        <ConfirmSend tell={tell} to={left} subject={tell.subject} busy={busy} onConfirm={onConfirm} onCancel={onCancel} />
      )}
    </div>
  );
}

/** The table's rows. Only those in view of the page are built, so 5,000 results cost a screenful (gap 46, D-DS-138). */
function ResultRows({ rows }: { rows: Person[] }) {
  const body = useRef<HTMLTableSectionElement>(null);
  const slots = useRowWindow(rows.length, body, 41);
  return (
    <tbody ref={body}>
      <TableGap height={slots.before} columns={3} />
      {slots.shown.map((slot) => {
        const p = rows[slot.index];
        if (!p) return null;
        return (
          <tr key={p.email} data-index={slot.index} ref={slots.measure}>
            <td>{p.name}</td>
            <td>{p.email}</td>
            <td className={styles.result}>
              {p.outcome === "failed" ? (
                <RefusedLine announce={false}>Failed. {p.message}</RefusedLine>
              ) : (
                <span className={styles.done}>{p.outcome === "told" ? "Told" : "Sent"}</span>
              )}
            </td>
          </tr>
        );
      })}
      <TableGap height={slots.after} columns={3} />
    </tbody>
  );
}
