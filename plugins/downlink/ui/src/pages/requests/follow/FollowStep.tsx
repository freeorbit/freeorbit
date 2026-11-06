import { useState } from "react";

import {
  commands,
  openMailDraft,
  openWebAddress,
  pickSaveTarget,
  type RequestView,
  unwrap,
  useAction,
} from "@freeorbit/plugin-client";
import { Button, ErrorLine, Icon } from "@freeorbit/ui-kit";

import { StepHelp } from "../../../StepHelp.tsx";
import { RightsAsk } from "../assistant.tsx";
import { today } from "../../today.ts";
import { copyText } from "../copy.ts";
import { mailDraft } from "../mailDraft.ts";
import { Timeline } from "../wait/Timeline.tsx";
import styles from "../Requests.module.css";
import followStyles from "./Follow.module.css";
import type { FollowMode } from "./followLines.ts";


/** "Information Commissioner's Office", without a leading "The", after "To the". */
function regulatorName(view: RequestView): string {
  const name = view.follow.regulator?.name ?? "regulator";
  return name.replace(/^The /, "");
}

/**
 * Follow up: the reminder (dr-requests-reminder, DR-12) or the complaint
 * (dr-requests-complaint, DR-13). The user sends each one; Downlink keeps it
 * as sent when they mark it.
 */
export function FollowStep({
  view,
  mode,
  onMode,
  onView,
}: {
  view: RequestView;
  mode: FollowMode;
  onMode: (mode: FollowMode | null) => void;
  onView: (next: RequestView) => void;
}) {
  const template = mode === "reminder" ? view.follow.reminder : view.follow.complaint;
  const [text, setText] = useState(template);
  // Each letter is marked with the day it went, today unless changed (DR-12, DR-13, E2E-008).
  const [sentOn, setSentOn] = useState(today());
  const [reference, setReference] = useState("");
  const [marking, setMarking] = useState(false);
  const [note, setNote] = useState<string | null>(null);
  const { busy, error, run } = useAction();
  const name = view.company.name;
  const regulator = view.follow.regulator;

  async function copy() {
    await run(async () => {
      const what = mode === "reminder" ? "reminder" : "complaint";
      setNote(
        !(await copyText(text))
          ? `Downlink could not copy the ${what}. Select it above and copy it yourself.`
          : mode === "reminder"
            ? "The reminder is copied."
            : "The complaint is copied. Paste it into the regulator's page.",
      );
    });
  }

  async function draft(to: string) {
    await run(async () => {
      const { address, bodyLeftOut } = mailDraft(to, "Reminder: my data protection request", text);
      const copied = bodyLeftOut && (await copyText(text));
      await openMailDraft(address);
      setNote(
        !bodyLeftOut
          ? "The draft is open in your mail app. Nothing is sent until you send it there."
          : copied
            ? "The reminder is too long for a mail draft, so the draft has the subject only. It is copied: paste it in."
            : "The reminder is too long for a mail draft, so the draft has the subject only. Select it above and copy it yourself.",
      );
    });
  }

  async function save() {
    await run(async () => {
      const path = await pickSaveTarget({
        title: "Save the letter",
        defaultPath: `Complaint about ${name}.txt`,
        filters: [{ name: "Text", extensions: ["txt"] }],
      });
      if (!path) return;
      await unwrap(commands.downlinkSaveFollowLetter(path, text));
      setNote(`The letter is saved. Print it and post it to ${regulator?.address ?? "the regulator"} yourself.`);
    });
  }

  async function mark() {
    await run(async () => {
      const kind = mode === "reminder" ? "reminder-sent" : "complaint-sent";
      const value = mode === "complaint" && reference.trim() ? reference.trim() : null;
      const next = await unwrap(commands.downlinkMark(view.id, { kind, on: sentOn, note: "", value, ticks: [], letter: text }, today()));
      onView(next);
      onMode(null);
    });
  }

  const dateField = (
    <div className={styles.inlineField}>
      <label htmlFor="follow-on">On:</label>
      <input
        id="follow-on"
        type="date"
        className={styles.input}
        value={sentOn}
        min={view.sentOn ?? undefined}
        max={today()}
        disabled={busy}
        onChange={(event) => event.target.value && setSentOn(event.target.value)}
      />
    </div>
  );

  const letter = (
    <>
      <div className={styles.letterHead}>
        <span className={styles.letterLabel}>{mode === "reminder" ? "The reminder" : `To the ${regulatorName(view)}`}</span>
        <button type="button" className={`${styles.link} ${styles.pushRight}`} disabled={busy || text === template} onClick={() => setText(template)}>
          Use the template
        </button>
      </div>
      <textarea
        className={`${styles.letter} ${followStyles.letter}`}
        aria-label={mode === "reminder" ? "The reminder" : "The complaint"}
        value={text}
        disabled={busy}
        onChange={(event) => setText(event.target.value)}
      />
    </>
  );

  if (mode === "reminder") {
    const email = view.company.contact.email;
    return (
      <div className={styles.panelBody}>
        <StepHelp stepId="follow-reminder" title="About a reminder">
          {view.lateDays
            ? "The law does not require a reminder, but one often works. It does not move the deadline, which has already passed. If nothing comes in about two weeks, a complaint is the next step."
            : "The law does not require a reminder, but one often works. It does not move the deadline. If nothing comes in about two weeks, a complaint is the next step."}
        </StepHelp>
        <RightsAsk id={view.id} step="follow" />
        <Timeline view={view} />
        {letter}
        <div className={styles.buttons}>
          <Button disabled={busy} onClick={() => void copy()}>
            <Icon name="copy" />
            Copy
          </Button>
          {email && (
            <Button disabled={busy} onClick={() => void draft(email)}>
              <Icon name="mailDraft" />
              Open as a draft
            </Button>
          )}
          {dateField}
          <Button variant="primary" disabled={busy || !text.trim()} onClick={() => void mark()}>
            Mark reminder sent
          </Button>
          {view.follow.canComplain && (
            <button type="button" className={`${styles.link} ${styles.pushRight}`} disabled={busy} onClick={() => onMode("complaint")}>
              Complain now instead
            </button>
          )}
        </div>
        {note && <p className={styles.muted}>{note}</p>}
        <ErrorLine text={error} />
      </div>
    );
  }

  return (
    <div className={styles.panelBody}>
      <StepHelp stepId="follow-complaint" title="About complaining">
        The regulator for where you live takes complaints for free. It can order a company to answer, but it may take months,
        and it does not act as your lawyer. You send the complaint through its own page.
      </StepHelp>
      <RightsAsk id={view.id} step="follow" />
      {letter}
      <div className={styles.label}>What the regulator usually wants with it</div>
      <ul className={followStyles.attachments}>
        {view.follow.attachments.map((item) => (
          <li key={item.what} className={item.kept ? followStyles.kept : undefined}>
            <Icon name={item.kept ? "done" : "none"} />
            <span className={styles.grow}>{item.what}</span>
            <span className={styles.muted}>{item.note}</span>
          </li>
        ))}
      </ul>
      {marking ? (
        <div className={styles.box}>
          <label className={styles.boxTitle} htmlFor="complaint-reference">
            The regulator's reference, if it gave one
          </label>
          <input
            id="complaint-reference"
            className={styles.input}
            value={reference}
            disabled={busy}
            onChange={(event) => setReference(event.target.value)}
          />
          {dateField}
          <div className={styles.buttons}>
            <Button variant="primary" disabled={busy || !text.trim()} onClick={() => void mark()}>
              Save
            </Button>
            <Button disabled={busy} onClick={() => setMarking(false)}>
              Cancel
            </Button>
          </div>
        </div>
      ) : (
        <div className={styles.buttons}>
          <Button disabled={busy} onClick={() => void copy()}>
            <Icon name="copy" />
            Copy
          </Button>
          {regulator && (
            <Button disabled={busy} onClick={() => void run(() => openWebAddress(regulator.complaintPage))}>
              <Icon name="external" />
              Open the complaint page
            </Button>
          )}
          {regulator?.address && (
            <Button disabled={busy} onClick={() => void save()}>
              <Icon name="print" />
              Save the letter
            </Button>
          )}
          <Button variant="primary" disabled={busy} onClick={() => setMarking(true)}>
            Mark complaint sent
          </Button>
        </div>
      )}
      {note && <p className={styles.muted}>{note}</p>}
      <ErrorLine text={error} />
    </div>
  );
}
