import { Fragment, useEffect, useState } from "react";

import { commands, errorText, type RequestRow, type RequestView, unwrap, useAction } from "@freeorbit/plugin-client";
import { ErrorLine, Icon, Pill, Status, type StatusState } from "@freeorbit/ui-kit";

import { contactLine, shortDate } from "../companyLines.ts";
import { today } from "../today.ts";
import { AskStep } from "./AskStep.tsx";
import { LetterStep } from "./LetterStep.tsx";
import { SendStep } from "./SendStep.tsx";
import { rowStatus } from "./progressLines.ts";
import { WaitStep } from "./WaitStep.tsx";
import styles from "./Requests.module.css";

type Stage = "ask" | "letter" | "send";

const STAGES: { id: Stage | "wait" | "follow"; label: string }[] = [
  { id: "ask", label: "Ask" },
  { id: "send", label: "Send" },
  { id: "wait", label: "Wait" },
  { id: "follow", label: "Follow up" },
];

function stageStatus(id: string, view: RequestView | null, stage: Stage): { text: string; state: StatusState } {
  const sent = Boolean(view?.sentOn);
  if (id === "ask") return sent || stage === "send" ? { text: "Done", state: "done" } : { text: "In progress", state: "progress" };
  if (id === "send") {
    if (sent && view?.sentOn) return { text: `Sent ${shortDate(view.sentOn)}`, state: "done" };
    return stage === "send" ? { text: "In progress", state: "progress" } : { text: "Not yet", state: "none" };
  }
  if (!sent || !view) return { text: "Not yet", state: "none" };
  if (id === "wait") {
    if (view.status === "waiting-on-id") return { text: "Paused for ID", state: "waiting" };
    return rowStatus(view.status, view.deadline?.due ?? null, view.lateDays);
  }
  // Follow up's own steps arrive with chunk 31.
  if (view.lateDays || view.status === "answered-in-part") return { text: "Reminder offered", state: "none" };
  if (view.status === "refused") return { text: "Complaint offered", state: "none" };
  return { text: "If needed", state: "none" };
}

/** The open request: its path, then the step it is on (DR-06 to DR-08). */
export function RequestPanel({ row, onChanged }: { row: RequestRow; onChanged: (request?: number) => void }) {
  const [view, setView] = useState<RequestView | null>(null);
  const [stage, setStage] = useState<Stage>("ask");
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
  return (
    <section className={styles.panel}>
      <div className={styles.titleRow}>
        <h2 className={styles.title}>{row.company.name}</h2>
        <Pill tone="neutral">{view ? (view.law ?? "By hand") : row.byHand ? "By hand" : "Not started"}</Pill>
        <span className={styles.muted}>{view?.rights.length ? row.asked.join(", ") : contactLine(row.company.contact)}</span>
      </div>
      <ol className={styles.path} aria-label="Where this request is">
        {STAGES.map((item, index) => {
          const { text, state } = stageStatus(item.id, view, stage);
          const open = item.id === (sent ? "wait" : stage === "letter" ? "ask" : stage);
          return (
            <Fragment key={item.id}>
              {index > 0 && (
                <li className={styles.pathSep} aria-hidden>
                  <Icon name="next" size="small" />
                </li>
              )}
              <li className={open ? styles.pathOpen : undefined} aria-current={open ? "step" : undefined}>
                <span className={styles.pathLabel}>{item.label}</span>
                <Status state={state}>{text}</Status>
              </li>
            </Fragment>
          );
        })}
      </ol>

      {sent && view ? (
        <WaitStep
          view={view}
          onView={(next) => {
            setView(next);
            onChanged(next.id);
          }}
        />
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
      <ErrorLine text={error} />
    </section>
  );
}
