import { useState } from "react";

import { openWebAddress, type Finish, type WatchSender } from "@freeorbit/plugin-client";
import { today } from "@freeorbit/plugin-client/today";
import { Button, counted, ErrorLine, Icon, Inset, insetClass, NumberedStep, NumberedSteps, Pill, Row, Rows, RowText, SectionLabel } from "@freeorbit/ui-kit";

import { TAKEOUT_PAGE } from "../../plugin.ts";
import { StepHelp } from "../../parts/StepHelp.tsx";
import { dayLabel } from "../../text/format.ts";
import styles from "./Finish.module.css";

// gm-finish-watch and gm-finish-watch-takeout (GM-21). Nothing is added to
// Accounts until the user accepts a sender.
export function FinishWatch({
  finish,
  busy,
  onCheck,
  onChooseArchive,
  onDecide,
  onStop,
}: {
  finish: Finish;
  busy: boolean;
  onCheck: () => void;
  onChooseArchive: () => void;
  onDecide: (organization: string, accept: boolean) => void;
  onStop: (stopped: boolean) => void;
}) {
  const watch = finish.watch;
  const mailbox = watch.mode === "mailbox";
  const where = watch.newAddress ?? "your new mailbox";

  return (
    <section className={styles.pane}>
      <div className={styles.head}>
        <h2 className={styles.title}>Watch for services you missed</h2>
        {mailbox && <Pill tone={watch.stopped ? "skipped" : "progress"}>{watch.stopped ? "Stopped" : "Watching"}</Pill>}
      </div>
      <StepHelp stepId="finish.watch" title="About watching">
        {mailbox
          ? `Your Takeout is a snapshot. This app reads the senders of mail that Gmail forwards to ${where}, when it starts and while it is open. Nothing is added to Accounts until you accept it.`
          : `${unreadable(watch.problem, watch.providerName ?? null, where)} A newer Takeout shows senders since your first one. It is only read for new senders. Your archive in Prepare and your move stay as they are. Nothing is added to Accounts until you accept it.`}
      </StepHelp>

      {mailbox && (
        <Inset className={styles.inset}>
          <span>{checkedLine(finish)}</span>
          <Button variant="text" size="small" disabled={busy || watch.checking || watch.readingTakeout || watch.stopped} onClick={onCheck}>
            {watch.checking ? "Checking…" : "Check now"}
          </Button>
        </Inset>
      )}
      {(!mailbox || watch.problem === "unreachable") && (
        <TakeoutSteps watch={watch} busy={busy} onChooseArchive={onChooseArchive} />
      )}

      <ErrorLine text={watch.failed} />
      <Proposals watch={watch} mailbox={mailbox} busy={busy} onDecide={onDecide} />

      {mailbox && (
        <div className={styles.foot}>
          <Button size="small" disabled={busy} onClick={() => onStop(!watch.stopped)}>
            {watch.stopped ? "Start watching" : "Stop watching"}
          </Button>
          <span className={styles.footNote}>
            {watch.stopped
              ? "Nothing new is proposed while watching is stopped."
              : "Watching goes on after you finish, until you stop it here."}
          </span>
        </div>
      )}
    </section>
  );
}

/** The two Takeout steps: ask Google for a newer archive, then pick it (gm-finish-watch-takeout). */
function TakeoutSteps({ watch, busy, onChooseArchive }: { watch: Finish["watch"]; busy: boolean; onChooseArchive: () => void }) {
  return (
    <NumberedSteps className={styles.steps}>
      <NumberedStep number={1}>
        <p>Ask Google for a new Takeout with Mail ticked. Google mails you a link when it is ready.</p>
        <Button size="small" onClick={() => void openWebAddress(TAKEOUT_PAGE)}>
          Open Google Takeout
          <Icon name="external" />
        </Button>
      </NumberedStep>
      <NumberedStep number={2}>
        <p>
          Pick the new archive.
          {watch.archiveRead ? ` Last looked at ${watch.archive ?? "an archive"} on ${dayLabel(watch.archiveRead)}.` : ""}
        </p>
        <Button size="small" disabled={busy || watch.checking || watch.readingTakeout} onClick={onChooseArchive}>
          {watch.readingTakeout ? "Looking for new senders…" : "Choose a newer archive"}
        </Button>
      </NumberedStep>
    </NumberedSteps>
  );
}

/** The new services to review, each with its sender row, and the dismissed ones behind their toggle. */
function Proposals({
  watch,
  mailbox,
  busy,
  onDecide,
}: {
  watch: Finish["watch"];
  mailbox: boolean;
  busy: boolean;
  onDecide: (organization: string, accept: boolean) => void;
}) {
  const [showDismissed, setShowDismissed] = useState(false);
  return (
    <>
      {/* The label, and the count beside it in plain words (MOD-322). */}
      <div className={styles.labelRow}>
        <SectionLabel as="span" flush>
          New services
        </SectionLabel>
        <span className={styles.count}>{reviewLine(watch, mailbox)}</span>
      </div>
      {watch.pending.length > 0 && (
        <Rows>
          {watch.pending.map((sender) => (
            <SenderRow key={sender.organization} sender={sender} busy={busy} onDecide={onDecide} />
          ))}
        </Rows>
      )}
      <p className={styles.faint}>
        An added service starts as To do in Accounts.
        {watch.dismissed.length > 0 && ` ${counted(watch.dismissed.length, "dismissed service stays", "dismissed services stay")} dismissed. `}
        {watch.dismissed.length > 0 && (
          <Button variant="text" size="small" onClick={() => setShowDismissed(!showDismissed)}>
            {showDismissed ? "Hide dismissed" : "Show dismissed"}
          </Button>
        )}
      </p>
      {showDismissed && watch.dismissed.length > 0 && (
        <ul className={insetClass(false, styles.list)}>
          {watch.dismissed.map((sender) => (
            <li key={sender.organization}>{sender.name}</li>
          ))}
        </ul>
      )}
    </>
  );
}

// One proposed service with its sender, count, first date, and kinds.
function SenderRow({
  sender,
  busy,
  onDecide,
}: {
  sender: WatchSender;
  busy: boolean;
  onDecide: (organization: string, accept: boolean) => void;
}) {
  const parts = [
    sender.address,
    sender.count === 1
      ? `1 message${sender.earliest ? ` on ${dayLabel(sender.earliest)}` : ""}`
      : `${counted(sender.count, "message", "messages")}${sender.earliest ? `, first on ${dayLabel(sender.earliest)}` : ""}`,
    sender.kinds.map((kind) => kind.charAt(0).toUpperCase() + kind.slice(1)).join(", "),
  ].filter(Boolean);
  return (
    <Row
      near
      trail={
        <span className={styles.acts}>
          <Button size="small" disabled={busy} onClick={() => onDecide(sender.organization, false)}>
            Dismiss
          </Button>
          <Button variant="primary" size="small" disabled={busy} onClick={() => onDecide(sender.organization, true)}>
            Add to Accounts
          </Button>
        </span>
      }
    >
      <RowText title={sender.name} detail={parts.join(" · ")} />
    </Row>
  );
}

// When the last check ran, and how much forwarded mail it saw.
function checkedLine(finish: Finish): string {
  const watch = finish.watch;
  if (watch.stopped) return "Watching is stopped. The services below still wait for you.";
  if (!watch.checked) return "Not checked yet. The first check runs now and then while the app is open.";
  const [day = "", time = ""] = watch.checked.split(" ");
  const when = day === today() ? "today" : `on ${dayLabel(day)}`;
  // Forwarded mail is counted from the Prepare Takeout's newest mail (gm-finish-watch).
  const since = watch.takeoutOn ? `since your Takeout of ${dayLabel(watch.takeoutOn)}` : "so far";
  return `Checked ${when} at ${time}. ${counted(watch.forwarded, "forwarded message", "forwarded messages")} ${since}.`;
}

// Why the new mailbox cannot be read, in the user's words.
function unreadable(problem: Finish["watch"]["problem"], provider: string | null, where: string): string {
  switch (problem) {
    case "no-imap":
      return `This app cannot read a ${provider ?? "new"} mailbox, so it cannot watch ${where}.`;
    case "not-connected":
      return `This app is not signed in to ${where}, so it cannot watch it. Connecting happens in Move.`;
    case "refused":
      return `${where} refused this app's sign-in, so it cannot be watched.`;
    default:
      return `This app could not reach ${where}, so it cannot be watched right now.`;
  }
}

/** What is waiting, and after a newer Takeout was read with nothing new, that it was read (E2E-037). */
function reviewLine(watch: Finish["watch"], mailbox: boolean): string {
  if (watch.pending.length > 0) return `${watch.pending.length} to review`;
  if (!mailbox && watch.archiveRead) return `Read ${watch.archive ?? "the archive"}. Nothing new to review.`;
  return "Nothing to review";
}
