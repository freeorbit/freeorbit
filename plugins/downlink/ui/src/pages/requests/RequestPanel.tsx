import { Fragment, useEffect, useState } from "react";

import { commands, errorText, type RequestRow, type RequestView, unwrap, useAction } from "@freeorbit/plugin-client";
import { ErrorLine, Icon, Pill, Status, type StatusState } from "@freeorbit/ui-kit";

import { contactLine, shortDate } from "../companyLines.ts";
import { today } from "../today.ts";
import { AskStep } from "./AskStep.tsx";
import { CloseDialog } from "./follow/CloseDialog.tsx";
import { ClosedStep } from "./follow/ClosedStep.tsx";
import { type FollowMode, FollowStep } from "./follow/FollowStep.tsx";
import { LetterStep } from "./LetterStep.tsx";
import { SendStep } from "./send/SendStep.tsx";
import { rowStatus } from "./wait/progressLines.ts";
import { WaitStep } from "./wait/WaitStep.tsx";
import styles from "./Requests.module.css";

type Stage = "ask" | "letter" | "send";

const STAGES: { id: Stage | "wait" | "follow"; label: string }[] = [
  { id: "ask", label: "Ask" },
  { id: "send", label: "Send" },
  { id: "wait", label: "Wait" },
  { id: "follow", label: "Follow up" },
];

/** Where a sent request opens: the reminder when it is late with none sent, the complaint two weeks after one, else Wait (DR-12, DR-13). */
export function openingFollow(view: RequestView, today: string): FollowMode | null {
  const follow = view.follow;
  if (!view.sentOn || follow.closed || follow.complainedOn) return null;
  if (view.lateDays && follow.canRemind && !follow.remindedOn) return "reminder";
  if (follow.remindedOn && follow.canComplain && follow.complainFrom && follow.complainFrom <= today) return "complaint";
  return null;
}

/** The Wait stage of a closed request: how the company last answered, or that it did not (dr-requests-closed). */
function closedWait(view: RequestView): { text: string; state: StatusState } {
  const last = [...view.events].reverse().find((event) => event.kind === "answered" || event.kind === "refused");
  if (last?.kind === "answered") return { text: "Answered", state: "done" };
  if (last?.kind === "refused") return { text: "Refused", state: "failed" };
  return { text: "No answer", state: "none" };
}

function stageStatus(id: string, view: RequestView | null, stage: Stage, follow: FollowMode | null): { text: string; state: StatusState } {
  const sent = Boolean(view?.sentOn);
  if (id === "ask") return sent || stage === "send" ? { text: "Done", state: "done" } : { text: "In progress", state: "progress" };
  if (id === "send") {
    if (sent && view?.sentOn) return { text: `Sent ${shortDate(view.sentOn)}`, state: "done" };
    return stage === "send" ? { text: "In progress", state: "progress" } : { text: "Not yet", state: "none" };
  }
  if (!sent || !view) return { text: "Not yet", state: "none" };
  if (id === "wait") {
    if (view.follow.closed) return closedWait(view);
    if (view.status === "waiting-on-id") return { text: "Paused for ID", state: "waiting" };
    return rowStatus(view.status, view.deadline?.due ?? null, view.lateDays);
  }
  const closed = view.follow.closed;
  if (closed) return { text: `Closed ${shortDate(closed.on)}`, state: closed.outcome === "done" ? "done" : "skipped" };
  if (follow) return { text: follow === "reminder" ? "Reminder" : "Complaint", state: "progress" };
  if (view.follow.complainedOn) return { text: "Complaint sent", state: "progress" };
  if (view.follow.remindedOn) return { text: "Reminder sent", state: "progress" };
  if (view.follow.canRemind) return { text: "Reminder offered", state: "none" };
  if (view.follow.canComplain) return { text: "Complaint offered", state: "none" };
  return { text: "If needed", state: "none" };
}

/** The open request: its path, then the step it is on (DR-06 to DR-08). */
export function RequestPanel({ row, onChanged }: { row: RequestRow; onChanged: (request?: number) => void }) {
  const [view, setView] = useState<RequestView | null>(null);
  const [stage, setStage] = useState<Stage>("ask");
  const [follow, setFollow] = useState<FollowMode | null>(null);
  const [closing, setClosing] = useState(false);
  const { busy, error, setError, run } = useAction();

  useEffect(() => {
    const id = row.request;
    if (id == null) return;
    let gone = false;
    unwrap(commands.downlinkRequest(id, today()))
      .then((next) => {
        if (gone) return;
        setView(next);
        if (!next.sentOn && next.rights.length) setStage("letter");
        setFollow(openingFollow(next, today()));
      })
      .catch((err) => {
        if (!gone) setError(errorText(err));
      });
    return () => {
      gone = true;
    };
  }, [row.request]);

  // A request comes into being when the user chooses what to ask the first time.
  async function chooseRights(rights: RequestView["rights"], correction: string) {
    await run(async () => {
      const started = view ?? (await unwrap(commands.downlinkStartRequest(row.company.id, today())));
      const next = await unwrap(commands.downlinkSetRights(started.id, rights, correction, today()));
      setView(next);
      setStage("letter");
      if (!view) onChanged(next.id);
    });
  }

  const sent = Boolean(view?.sentOn);
  const closed = view?.follow.closed ?? null;
  const changed = (next: RequestView) => {
    setView(next);
    onChanged(next.id);
  };
  // The Wait stage is open while the company owes the next move; Follow up while the user does, or once closed.
  const atFollow = sent && (follow !== null || closed !== null);
  // On an open, sent request the user can move between Wait and the letter Follow up offers.
  const pathTarget = (id: string): FollowMode | "wait" | null => {
    if (!view || !sent || closed) return null;
    if (id === "wait") return "wait";
    if (id === "follow") return openingFollow(view, today()) ?? (view.follow.canRemind ? "reminder" : view.follow.canComplain ? "complaint" : null);
    return null;
  };
  return (
    <section className={styles.panel}>
      <div className={styles.titleRow}>
        <h2 className={styles.title}>{row.company.name}</h2>
        <Pill tone="neutral">{view ? (view.law ?? "By hand") : row.byHand ? "By hand" : "Not started"}</Pill>
        <span className={styles.muted}>{view?.rights.length ? row.asked.join(", ") : contactLine(row.company.contact)}</span>
        {closed && (
          <span className={styles.pushRight}>
            <Pill tone={closed.outcome === "done" ? "done" : "skipped"}>{closed.outcome === "done" ? "Closed as done" : "Given up"}</Pill>
          </span>
        )}
      </div>
      <ol className={styles.path} aria-label="Where this request is">
        {STAGES.map((item, index) => {
          const { text, state } = stageStatus(item.id, view, stage, follow);
          const open = item.id === (atFollow ? "follow" : sent ? "wait" : stage === "letter" ? "ask" : stage);
          return (
            <Fragment key={item.id}>
              {index > 0 && (
                <li className={styles.pathSep} aria-hidden>
                  <Icon name="next" size="small" />
                </li>
              )}
              <li className={open ? styles.pathOpen : undefined} aria-current={open ? "step" : undefined}>
                {pathTarget(item.id) && !open ? (
                  <button type="button" className={styles.pathButton} aria-label={`Go to ${item.label}`} onClick={() => {
                      const target = pathTarget(item.id);
                      setFollow(target === "wait" ? null : target);
                    }}>
                    <span className={styles.pathLabel}>{item.label}</span>
                    <Status state={state}>{text}</Status>
                  </button>
                ) : (
                  <>
                    <span className={styles.pathLabel}>{item.label}</span>
                    <Status state={state}>{text}</Status>
                  </>
                )}
              </li>
            </Fragment>
          );
        })}
      </ol>

      {sent && view && closed ? (
        <ClosedStep
          view={view}
          onView={(next) => {
            changed(next);
            setFollow(openingFollow(next, today()));
          }}
          onAsked={(next) => onChanged(next.id)}
        />
      ) : sent && view && follow ? (
        <FollowStep key={follow} view={view} mode={follow} onMode={setFollow} onView={changed} />
      ) : sent && view ? (
        <WaitStep view={view} onView={changed} onFollow={setFollow} onClose={() => setClosing(true)} />
      ) : stage === "ask" ? (
        <AskStep row={row} view={view} busy={busy} onNext={(rights, correction) => void chooseRights(rights, correction)} />
      ) : stage === "letter" && view ? (
        <LetterStep
          view={view}
          onView={(next) => {
            setView(next);
            onChanged(next.id);
          }}
          onBack={() => setStage("ask")}
          onNext={() => setStage("send")}
        />
      ) : stage === "send" && view ? (
        <SendStep
          view={view}
          onBack={() => setStage("letter")}
          onSent={(next) => {
            setView(next);
            onChanged(next.id);
          }}
        />
      ) : null}
      {closing && view && (
        <CloseDialog
          view={view}
          onCancel={() => setClosing(false)}
          onClosed={(next) => {
            setClosing(false);
            setFollow(null);
            changed(next);
          }}
        />
      )}
      <ErrorLine text={error} />
    </section>
  );
}
