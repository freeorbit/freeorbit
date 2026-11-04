import { useState } from "react";

import { commands, type RequestView, unwrap, useAction } from "@freeorbit/plugin-client";
import { Button, ErrorLine } from "@freeorbit/ui-kit";

import { mediumDate, shortDate } from "../companyLines.ts";
import { today } from "../today.ts";
import { daysLeftLine, lateLine } from "./progressLines.ts";
import styles from "./Requests.module.css";

/** The rule's first sentence, as the due box says it: "One month from the day they got it." */
function dayOne(words: string | null | undefined): string {
  const text = words ?? "";
  const end = text.indexOf(". ");
  const first = end === -1 ? text : text.slice(0, end + 1);
  return first.replace("the day the company gets your request", "the day they got it");
}

/** When the answer is due, the rule in words, and "Change the dates" (DR-08, DR-09). */
export function DueBox({
  view,
  onView,
  words,
}: {
  view: RequestView;
  onView: (next: RequestView) => void;
  /** Words in place of the rule, such as why an extension stops at the law's limit. */
  words?: string;
}) {
  const [open, setOpen] = useState(false);
  const [sent, setSent] = useState(view.sentOn ?? today());
  const [received, setReceived] = useState(view.receivedOn ?? view.deadline?.received ?? sent);
  // A received day the user typed is kept; otherwise the law's rule works it out from the sent day.
  const [ownReceived, setOwnReceived] = useState(view.receivedOn != null);
  const { busy, error, run } = useAction();
  const line = view.deadline;
  // Days left or late only while the company still owes an answer.
  const owes = view.status === "sent" || view.status === "acknowledged" || view.status === "extended";
  const way = view.sentBy === "post" ? "by post" : view.sentBy === "form" ? "through their web form" : "by email";
  const sentLine = view.sentOn ? `Sent ${shortDate(view.sentOn)} ${way}` : "";
  const got = line
    ? line.receivedIsGuess
      ? `${sentLine}. It should have arrived by ${shortDate(line.received)}, a guess.`
      : line.received === view.sentOn
        ? `${sentLine}, so they got it that day.`
        : `${sentLine}. They got it on ${shortDate(line.received)}.`
    : "";

  async function save() {
    await run(async () => {
      onView(await unwrap(commands.downlinkSetDates(view.id, sent, ownReceived ? received : null, today())));
      setOpen(false);
    });
  }

  return (
    <div>
      <div className={styles.dueBox}>
        <div>
          <div className={styles.dueLabel}>Due</div>
          <div className={styles.dueValue}>{line?.due ? mediumDate(line.due) : line ? "Paused" : "No due date"}</div>
        </div>
        {line?.due && owes && (
          <div>
            <div className={styles.dueLabel}>{view.lateDays ? "Late" : "Left"}</div>
            <div className={view.lateDays ? styles.dueLate : styles.dueLeft}>
              {view.lateDays ? lateLine(view.lateDays).replace("Late ", "") : daysLeftLine(line.due, today())}
            </div>
          </div>
        )}
        <div className={styles.dueWords}>
          {words ?? (line ? `${dayOne(view.ruleWords)} ${got}` : "A request kept by hand has no due date.")}
        </div>
        {!open && !words && (
          <button type="button" className={styles.link} onClick={() => setOpen(true)}>
            Change the dates
          </button>
        )}
      </div>
      {open && (
        <div className={styles.box}>
          <div className={styles.boxTitle}>Change the dates</div>
          <div className={styles.formRow}>
            <label htmlFor="dates-sent" className={styles.formLabel}>
              Sent on:
            </label>
            <input id="dates-sent" type="date" className={styles.input} value={sent} max={today()} onChange={(event) => {
                if (!event.target.value) return;
                setSent(event.target.value);
                if (!ownReceived) setReceived(event.target.value);
              }} />
          </div>
          <div className={styles.formRow}>
            <label htmlFor="dates-received" className={styles.formLabel}>
              They got it on:
            </label>
            <div className={styles.formField}>
              <input id="dates-received" type="date" className={styles.input} value={received} min={sent} max={today()} onChange={(event) => {
                  if (!event.target.value) return;
                  setReceived(event.target.value);
                  setOwnReceived(true);
                }} />
              <p className={styles.muted}>The same day for email and web forms. For post, the day it arrived, if you know it.</p>
            </div>
          </div>
          <div className={styles.buttons}>
            <Button variant="primary" disabled={busy} onClick={() => void save()}>
              Save
            </Button>
            <Button disabled={busy} onClick={() => setOpen(false)}>
              Cancel
            </Button>
          </div>
          <ErrorLine text={error} />
        </div>
      )}
    </div>
  );
}
