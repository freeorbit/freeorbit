import { useEffect, useState } from "react";

import { commands, errorText, type RequestRow, type RequestView, unwrap, useAction } from "@freeorbit/plugin-client";
import { ErrorLine, Pill } from "@freeorbit/ui-kit";

import { contactLine, mediumDate } from "../companyLines.ts";
import { today } from "../today.ts";
import { AskStep } from "./AskStep.tsx";
import { LetterStep } from "./LetterStep.tsx";
import { SendStep } from "./SendStep.tsx";
import styles from "./Requests.module.css";

type Stage = "ask" | "letter" | "send";

const STAGES: { id: Stage | "wait" | "follow"; label: string }[] = [
  { id: "ask", label: "Ask" },
  { id: "send", label: "Send" },
  { id: "wait", label: "Wait" },
  { id: "follow", label: "Follow up" },
];

function stageStatus(id: string, view: RequestView | null, stage: Stage): string {
  const sent = Boolean(view?.sentOn);
  if (id === "ask") return sent || stage === "send" ? "Done" : "In progress";
  if (id === "send") return sent ? "Done" : stage === "send" ? "In progress" : "Not yet";
  // Wait comes with chunk 30, and Follow up with chunk 31.
  return "Not yet";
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
        {STAGES.map((item) => (
          <li key={item.id} className={item.id === (stage === "letter" ? "ask" : stage) && !sent ? styles.pathOpen : undefined}>
            <span className={styles.pathLabel}>{item.label}</span>
            <span className={styles.muted}>{stageStatus(item.id, view, stage)}</span>
          </li>
        ))}
      </ol>

      {sent && view ? (
        <SentSummary view={view} />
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

/** A sent request until the Wait step arrives with chunk 30: the dates and the letter as sent. */
function SentSummary({ view }: { view: RequestView }) {
  const way = view.sentBy === "post" ? "by post" : view.sentBy === "form" ? "through the web form" : "by email";
  return (
    <div>
      <p className={styles.lead}>
        Sent on {mediumDate(view.sentOn ?? "")} {way}.{" "}
        {view.due
          ? `${view.due.receivedIsGuess ? "It should arrive by" : "They got it on"} ${mediumDate(view.due.received)}, so the answer is due ${mediumDate(view.due.due)}.`
          : "No due date is worked out for a request by hand."}
      </p>
      <div className={styles.letterLabel}>The letter as sent</div>
      <pre className={styles.sentLetter}>{view.letter}</pre>
    </div>
  );
}
