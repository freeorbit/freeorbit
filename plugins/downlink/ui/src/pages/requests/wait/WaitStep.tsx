import { commands, type RequestView, unwrap, useAction } from "@freeorbit/plugin-client";
import { Button, ErrorLine, Icon, Panel, SectionLabel } from "@freeorbit/ui-kit";
import { counted } from "@freeorbit/ui-kit/format";

import { StepHelp } from "../../../parts/StepHelp.tsx";
import { RightsAsk } from "../assistant.tsx";
import { dayMonth, shortDate } from "../../../text/dates.ts";
import { today } from "../../../text/today.ts";
import type { FollowMode } from "../follow/followLines.ts";
import { DueBox } from "./DueBox.tsx";
import { IdBox } from "./IdBox.tsx";
import { MarkForm } from "./MarkForm.tsx";
import { canComplain, capLine, deadlineHelp, extensionHelp, marksFor } from "./dueLines.ts";
import { STATUS_LABEL } from "./progressLines.ts";
import { Timeline } from "./Timeline.tsx";
import { WhatCame } from "./WhatCame.tsx";
import styles from "../Requests.module.css";
import stepStyles from "./Wait.module.css";

/** Where the reminder and the complaint stand, with the button to the next one (DR-12, DR-13). */
function FollowBox({ view, onView, onFollow }: { view: RequestView; onView: (next: RequestView) => void; onFollow: (mode: FollowMode) => void }) {
  const { busy, error, run } = useAction();
  const follow = view.follow;
  const byHand = view.law === null;
  let title: string;
  let text: string;
  let action: { label: string; go: () => void } | null = null;
  if (byHand) {
    // By hand: a plain reminder at any time, and no complaint (DR-07).
    if (!follow.canRemind && !follow.remindAgain) return null;
    title = follow.remindedOn ? `Reminder sent ${dayMonth(follow.remindedOn)}` : "No answer yet?";
    text = "A request by hand has no due date and no complaint. A reminder is the follow-up.";
    action = { label: follow.remindedOn ? "Another reminder" : "Write a reminder", go: () => onFollow("reminder") };
  } else if (follow.complainedOn) {
    title = `Complaint sent ${dayMonth(follow.complainedOn)}${follow.complaintReference ? `, reference ${follow.complaintReference}` : ""}`;
    text = "The regulator may take months. Mark its reply when it comes.";
    action = {
      label: "The regulator replied",
      go: () =>
        void run(async () =>
          onView(await unwrap(commands.downlinkMark(view.id, { kind: "regulator-replied", on: today(), note: "", value: null, ticks: [], letter: null }, today()))),
        ),
    };
  } else if (follow.remindedOn) {
    // A complaint can be started at any time; it is only suggested two weeks after the reminder (DR-12).
    if (!follow.complainAny) return null;
    const ready = follow.complainFrom != null && follow.complainFrom <= today();
    title = `Reminder sent ${dayMonth(follow.remindedOn)}`;
    text = ready
      ? "Two weeks have passed with nothing in full, so a complaint is the next step."
      : `If nothing comes by ${shortDate(follow.complainFrom ?? today())}, a complaint is the next step. You can complain now.`;
    action = { label: ready ? "Write the complaint" : "Complain now", go: () => onFollow("complaint") };
  } else if (view.status === "refused" && follow.canComplain) {
    title = `${view.company.name} refused`;
    text = "If you think the refusal is wrong, you can complain to the regulator.";
    action = { label: "Write the complaint", go: () => onFollow("complaint") };
  } else if (view.lateDays && follow.canRemind && view.status !== "answered-in-part") {
    // A part answer has its own reminder button, so it is not shown twice (E2E-019).
    title = "The deadline has passed";
    text = "A reminder often works. You can also complain now.";
    action = { label: "Write a reminder", go: () => onFollow("reminder") };
  } else {
    return null;
  }
  return (
    <Panel inner className={stepStyles.noteBox}>
      <div className={styles.grow}>
        <div className={stepStyles.noteTitle}>{title}</div>
        <div className={stepStyles.noteText}>{text}</div>
        <ErrorLine text={error} />
      </div>
      {follow.remindAgain && !follow.complainedOn && !byHand && (
        <Button disabled={busy} onClick={() => onFollow("reminder")}>
          Another reminder
        </Button>
      )}
      <Button variant="primary" disabled={busy} onClick={action.go}>
        {action.label}
      </Button>
    </Panel>
  );
}

/** The foot of a sent request: a line, and the button that closes it (DR-14). */
function Foot({ text, close, onClose }: { text: string; close: string; onClose: () => void }) {
  return (
    <div className={`${styles.actions} ${stepStyles.footNote}`}>
      <span className={styles.faint}>{text}</span>
      <Button className={styles.pushRight} onClick={onClose}>
        {close}
      </Button>
    </div>
  );
}

/**
 * A sent request, laid out per state as the frames are: dr-requests-wait,
 * -answered, -id, and -extended (DR-09 to DR-11), with where the reminder and
 * complaint stand and the button that closes it (DR-12 to DR-14).
 */
export function WaitStep({
  view,
  onView,
  onFollow,
  onClose,
}: {
  view: RequestView;
  onView: (next: RequestView) => void;
  onFollow: (mode: FollowMode) => void;
  onClose: () => void;
}) {
  const name = view.company.name;
  const line = view.deadline;
  const remind = view.follow.canRemind ? (
    <Button variant="primary" onClick={() => onFollow("reminder")}>
      Write a reminder
    </Button>
  ) : null;

  if (view.status === "waiting-on-id") {
    return (
      <div className={styles.panelBody}>
        <StepHelp stepId="wait-id" title="About proof of who you are">
          A company may ask for proof when it is not sure the request is yours. The deadline pauses until you send it, then
          starts again. It should ask only for what it needs: for an online account, a reply from your account's address or
          a login is usually enough.
        </StepHelp>
        <RightsAsk id={view.id} step="wait" />
        <Timeline view={view} onView={onView} />
        <IdBox view={view} onView={onView} />
      </div>
    );
  }

  if (view.status === "answered-in-part" || view.status === "answered-in-full") {
    const missing = view.lastAnswer?.missing ?? 0;
    const answered = view.lastAnswer;
    return (
      <div className={styles.panelBody}>
        <StepHelp stepId="wait-answer" title="About checking an answer">
          {`A full answer has the ${thingsBelow(view.answerItems.length)} below. Tick what ${name} sent. Keep their files and reply yourself: Downlink keeps only what you tick and your note.`}
        </StepHelp>
        <RightsAsk id={view.id} step="wait" />
        <Timeline view={view} onView={onView} />
        <WhatCame view={view} onView={onView} />
        {missing > 0 && !view.follow.remindedOn && !view.follow.complainedOn && (
          <Panel inner className={stepStyles.noteBox}>
            <div className={styles.grow}>
              <div className={stepStyles.noteTitle}>
                {counted(missing, "thing is", "things are")} missing
              </div>
              <div className={stepStyles.noteText}>
                A reminder can name {missing === 1 ? "it" : "them"}.
                {canComplain(view) ? " The deadline has passed, so you can also complain." : ""}
              </div>
            </div>
            {remind}
          </Panel>
        )}
        <FollowBox view={view} onView={onView} onFollow={onFollow} />
        <Foot
          text={`Status: ${STATUS_LABEL[view.status].toLowerCase()}, ${answered ? dayMonth(answered.on) : ""}.`}
          close="Close as done"
          onClose={onClose}
        />
      </div>
    );
  }

  if (view.status === "extended") {
    return (
      <div className={styles.panelBody}>
        <StepHelp stepId="wait-extended" title="About an extension">
          {extensionHelp(view.periods)}
        </StepHelp>
        <Timeline view={view} onView={onView} />
        <DueBox
          view={view}
          onView={onView}
          words={capLine(view)}
        />
        <Panel inner className={stepStyles.noteBox}>
          <Icon name="law" size="medium" />
          <span className={stepStyles.noteText}>
            A busy period is not usually a reason the law accepts. You can say so in a reminder, or wait until{" "}
            {line?.due ? shortDate(line.due) : "the due date"}.
          </span>
          {/* Once late, the box below offers the reminder, so it is not shown twice (E2E-019). */}
          {!view.follow.remindedOn && view.follow.canRemind && !view.lateDays && (
            <Button onClick={() => onFollow("reminder")}>Write a reminder</Button>
          )}
        </Panel>
        <FollowBox view={view} onView={onView} onFollow={onFollow} />
        <MarkForm view={view} onView={onView} kinds={marksFor(view.status)} />
        <Foot text="Each mark keeps its date, today unless you change it, and a note if you add one." close="Close the request" onClose={onClose} />
      </div>
    );
  }

  return (
    <div className={styles.panelBody}>
      <StepHelp stepId="wait" title="About the deadline">
        {deadlineHelp(name, view.periods)}
      </StepHelp>
      <DueBox view={view} onView={onView} />
      <SectionLabel flush>Progress</SectionLabel>
      <Timeline view={view} onView={onView} />
      <FollowBox view={view} onView={onView} onFollow={onFollow} />
      <MarkForm view={view} onView={onView} kinds={marksFor(view.status)} />
      <Foot text="Each mark keeps its date, today unless you change it, and a note if you add one." close="Close the request" onClose={onClose} />
    </div>
  );
}

/** "the six things" for a copy, "the three things" for a deletion: the list's own length. */
function thingsBelow(count: number): string {
  const words = ["no", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine"];
  return `${words[count] ?? count} ${count === 1 ? "thing" : "things"}`;
}
