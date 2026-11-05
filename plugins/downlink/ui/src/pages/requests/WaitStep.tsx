import type { RequestView } from "@freeorbit/plugin-client";
import { Icon } from "@freeorbit/ui-kit";

import { StepHelp } from "../../StepHelp.tsx";
import { mediumDate, shortDate } from "../companyLines.ts";
import { DueBox } from "./DueBox.tsx";
import { IdBox } from "./IdBox.tsx";
import { MarkForm } from "./MarkForm.tsx";
import { canComplain, capLine, deadlineHelp, extensionHelp, marksFor } from "./dueLines.ts";
import { STATUS_LABEL } from "./progressLines.ts";
import { Timeline } from "./Timeline.tsx";
import { WhatCame } from "./WhatCame.tsx";
import styles from "./Requests.module.css";

/**
 * A sent request, laid out per state as the frames are: dr-requests-wait,
 * -answered, -id, and -extended (DR-09 to DR-11). The reminder, the
 * complaint, and closing arrive with chunk 31, so their buttons are not shown yet.
 */
export function WaitStep({ view, onView }: { view: RequestView; onView: (next: RequestView) => void }) {
  const name = view.company.name;
  const line = view.deadline;

  if (view.status === "waiting-on-id") {
    return (
      <div className={styles.panelBody}>
        <StepHelp stepId="wait-id" title="About proof of who you are">
          A company may ask for proof when it is not sure the request is yours. The deadline pauses until you send it, then
          starts again. It should ask only for what it needs: for an online account, a reply from your account's address or
          a login is usually enough.
        </StepHelp>
        <Timeline view={view} />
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
          {`A full answer has the things below. Tick what ${name} sent. Keep their files and reply yourself: Downlink keeps only what you tick and your note.`}
        </StepHelp>
        <Timeline view={view} />
        <WhatCame view={view} onView={onView} />
        {missing > 0 && (
          <div className={styles.noteBox}>
            <div className={styles.grow}>
              <div className={styles.noteTitle}>
                {missing} {missing === 1 ? "thing is" : "things are"} missing
              </div>
              <div className={styles.noteText}>
                A reminder can name {missing === 1 ? "it" : "them"}.
                {canComplain(view) ? " The deadline has passed, so you can also complain." : ""}
              </div>
            </div>
          </div>
        )}
        <p className={styles.faint}>
          Status: {STATUS_LABEL[view.status].toLowerCase()}, {answered ? shortDate(answered.on) : ""}.
        </p>
      </div>
    );
  }

  if (view.status === "extended") {
    return (
      <div className={styles.panelBody}>
        <StepHelp stepId="wait-extended" title="About an extension">
          {extensionHelp(view.periods)}
        </StepHelp>
        <Timeline view={view} />
        <DueBox
          view={view}
          onView={onView}
          words={capLine(view)}
        />
        <div className={styles.noteBox}>
          <Icon name="law" size="medium" />
          <span className={styles.noteText}>
            A busy period is not usually a reason the law accepts. You can say so in a reminder, or wait until{" "}
            {line?.due ? mediumDate(line.due) : "the due date"}.
          </span>
        </div>
        <MarkForm view={view} onView={onView} kinds={marksFor(view.status)} />
      </div>
    );
  }

  return (
    <div className={styles.panelBody}>
      <StepHelp stepId="wait" title="About the deadline">
        {deadlineHelp(name, view.periods)}
      </StepHelp>
      <DueBox view={view} onView={onView} />
      <div className={styles.label}>Progress</div>
      <Timeline view={view} />
      <MarkForm view={view} onView={onView} kinds={marksFor(view.status)} />
      <p className={`${styles.faint} ${styles.footNote}`}>Each mark keeps its date, today unless you change it, and a note if you add one.</p>
    </div>
  );
}
