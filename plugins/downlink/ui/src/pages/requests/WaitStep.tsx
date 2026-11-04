import type { EventKind, RequestView } from "@freeorbit/plugin-client";

import { StepHelp } from "../../StepHelp.tsx";
import { mediumDate, shortDate } from "../companyLines.ts";
import { DueBox } from "./DueBox.tsx";
import { IdBox } from "./IdBox.tsx";
import { MarkForm } from "./MarkForm.tsx";
import { missingCount, STATUS_LABEL } from "./progressLines.ts";
import { Timeline } from "./Timeline.tsx";
import { WhatCame } from "./WhatCame.tsx";
import styles from "./Requests.module.css";

/** Which marks each status offers, as the Wait frames show them (DR-10). */
function marksFor(view: RequestView): EventKind[] {
  switch (view.status) {
    case "extended":
      return ["answered", "refused", "id-asked"];
    case "acknowledged":
      return ["id-asked", "extended", "answered", "refused"];
    case "refused":
      return ["answered"];
    default:
      return ["acknowledged", "id-asked", "extended", "answered", "refused"];
  }
}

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
    const missing = missingCount(view);
    const answered = [...view.events].reverse().find((event) => event.kind === "answered");
    return (
      <div className={styles.panelBody}>
        <StepHelp stepId="wait-answer" title="About checking an answer">
          {`A full answer has the things below. Tick what ${name} sent. Keep their files and reply yourself: Downlink keeps only what you tick and your note.`}
        </StepHelp>
        <Timeline view={view} />
        <WhatCame view={view} onView={onView} />
        {missing > 0 && (
          <div className={styles.box}>
            <div className={styles.boxTitle}>
              {missing} {missing === 1 ? "thing is" : "things are"} missing
            </div>
            <p className={styles.muted}>
              A reminder can name {missing === 1 ? "it" : "them"}.
              {view.lateDays || (line?.due && line.due < (answered?.on ?? "")) ? " The deadline has passed, so you can also complain." : ""}
            </p>
          </div>
        )}
        <p className={styles.faint}>
          Status: {STATUS_LABEL[view.status].toLowerCase()}, {answered ? shortDate(answered.on) : ""}.
        </p>
      </div>
    );
  }

  if (view.status === "extended") {
    const capped = line?.claimed && line.due && line.claimed > line.due;
    return (
      <div className={styles.panelBody}>
        <StepHelp stepId="wait-extended" title="About an extension">
          A company can take up to two more months for a complex request. It must tell you why within the first month. The
          due date moves only as far as the law allows.
        </StepHelp>
        <Timeline view={view} />
        <DueBox
          view={view}
          onView={onView}
          words={
            capped && line?.claimed && line.due
              ? `They said ${mediumDate(line.claimed)}. The law allows two more months at most, so the due date is ${mediumDate(line.due)}. Their date is kept in the progress.`
              : undefined
          }
        />
        <p className={styles.inset}>
          A busy period is not usually a reason the law accepts. You can say so in a reminder, or wait until{" "}
          {line?.due ? mediumDate(line.due) : "the due date"}.
        </p>
        <MarkForm view={view} onView={onView} kinds={marksFor(view)} />
      </div>
    );
  }

  return (
    <div className={styles.panelBody}>
      <StepHelp stepId="wait" title="About the deadline">
        {`${name} must answer within one month of getting your request. It can take up to two more months for a complex request, if it tells you why within the first month. If the date passes, you can send a reminder or complain.`}
      </StepHelp>
      <DueBox view={view} onView={onView} />
      <div className={styles.label}>Progress</div>
      <Timeline view={view} />
      <MarkForm view={view} onView={onView} kinds={marksFor(view)} />
      <p className={styles.faint}>Each mark keeps its date, today unless you change it, and a note if you add one.</p>
    </div>
  );
}
