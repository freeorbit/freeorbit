import { Fragment, useEffect, useState } from "react";

import { commands, errorText, type RequestRow, type RequestView, unwrap, useAction } from "@freeorbit/plugin-client";
import { Button, ErrorLine, Icon, Pill, Status } from "@freeorbit/ui-kit";

import { PLUGIN } from "../../plugin.ts";
import { contactLine } from "../../text/companyLines.ts";
import { RemoveDialog } from "../../parts/RemoveDialog.tsx";
import { today } from "../../text/today.ts";
import { AskStep, type FreshChoices, useNewChoices } from "./AskStep.tsx";
import { CloseDialog } from "./follow/CloseDialog.tsx";
import { ClosedStep } from "./follow/ClosedStep.tsx";
import { type FollowMode, openingFollow } from "./follow/followLines.ts";
import { FollowStep } from "./follow/FollowStep.tsx";
import { LetterStep } from "./letter/LetterStep.tsx";
import { openStage, pathTarget, type Stage, stageStatus } from "./path.ts";
import { SendStep } from "./send/SendStep.tsx";
import { WaitStep } from "./wait/WaitStep.tsx";
import styles from "./Requests.module.css";

const STAGES: { id: Stage | "wait" | "follow"; label: string }[] = [
  { id: "ask", label: "Ask" },
  { id: "send", label: "Send" },
  { id: "wait", label: "Wait" },
  { id: "follow", label: "Follow up" },
];

/**
 * Where the request is: Ask, Send, Wait, Follow up, each with its state. On
 * an open, sent request the user can move between Wait and the letter Follow
 * up offers (MOD-071).
 */
function RequestPath({
  view,
  stage,
  follow,
  atFollow,
  onFollow,
}: {
  view: RequestView | null;
  stage: Stage;
  follow: FollowMode | null;
  atFollow: boolean;
  onFollow: (mode: FollowMode | null) => void;
}) {
  const sent = Boolean(view?.sentOn);
  return (
    <ol className={styles.path} aria-label="Where this request is">
      {STAGES.map((item, index) => {
        const { text, state } = stageStatus(item.id, view, stage, follow);
        const open = item.id === openStage(stage, sent, atFollow);
        const target = pathTarget(item.id, view, today());
        return (
          <Fragment key={item.id}>
            {index > 0 && (
              <li className={styles.pathSep} aria-hidden>
                <Icon name="next" size="small" />
              </li>
            )}
            <li className={open ? styles.pathOpen : undefined} aria-current={open ? "step" : undefined}>
              {target && !open ? (
                <button
                  type="button"
                  className={styles.pathButton}
                  aria-label={`Go to ${item.label}`}
                  onClick={() => onFollow(target === "wait" ? null : target)}
                >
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
  );
}

/** The open request: its path, then the step it is on (DR-06 to DR-08), and Remove (DR-17). */
export function RequestPanel({
  row,
  onChanged,
  onRemoved,
}: {
  row: RequestRow;
  onChanged: (request?: number) => void;
  onRemoved: () => void;
}) {
  const [view, setView] = useState<RequestView | null>(null);
  const [stage, setStage] = useState<Stage>("ask");
  const [follow, setFollow] = useState<FollowMode | null>(null);
  const [closing, setClosing] = useState(false);
  const [removing, setRemoving] = useState(false);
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

  // Leaving a request ends what the assistant was pointed at on it (DR-18 to DR-20).
  useEffect(
    () => () => {
      void commands.clearAssistantTopic(PLUGIN);
    },
    [row.request],
  );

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

  const choices = useNewChoices(view);
  const sent = Boolean(view?.sentOn);
  const closed = view?.follow.closed ?? null;
  const changed = (next: RequestView) => {
    setView(next);
    onChanged(next.id);
  };
  // The Wait stage is open while the company owes the next move; Follow up while the user does, or once closed.
  const atFollow = sent && (follow !== null || closed !== null);
  return (
    <section className={styles.panel}>
      <RequestTitle row={row} view={view} law={(view ? view.law : choices.fresh?.law) ?? null} busy={busy} onRemove={() => setRemoving(true)} />
      <RequestPath view={view} stage={stage} follow={follow} atFollow={atFollow} onFollow={setFollow} />

      <StageStep
        row={row}
        view={view}
        choices={choices}
        stage={stage}
        follow={follow}
        busy={busy}
        onStage={setStage}
        onFollow={setFollow}
        onView={changed}
        onAsked={(next) => onChanged(next.id)}
        onRights={(rights, correction) => void chooseRights(rights, correction)}
        onRemove={() => setRemoving(true)}
        onClose={() => setClosing(true)}
      />
      {removing && (
        <RemoveDialog
          target={row.request == null ? { kind: "company", id: row.company.id } : { kind: "request", id: row.request }}
          onCancel={() => setRemoving(false)}
          onRemoved={onRemoved}
        />
      )}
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

/** The open request's title row: its name, its law, what it asks, and Remove or how it closed. */
function RequestTitle({
  row,
  view,
  law,
  busy,
  onRemove,
}: {
  row: RequestRow;
  view: RequestView | null;
  /** The request's law, or for one not started yet the law where the user lives. */
  law: string | null;
  busy: boolean;
  onRemove: () => void;
}) {
  const closed = view?.follow.closed ?? null;
  const byHand = view ? view.law == null : row.byHand;
  return (
    <div className={styles.titleRow}>
      <h2 className={styles.title}>{row.company.name}</h2>
      {(byHand || law) && <Pill tone="neutral">{byHand ? "By hand" : law}</Pill>}
      <span className={styles.muted}>{view?.rights.length ? row.asked.join(", ") : contactLine(row.company.contact)}</span>
      {!closed && (
        <span className={styles.pushRight}>
          <Button variant="danger" size="small" disabled={busy} onClick={onRemove}>
            Remove
          </Button>
        </span>
      )}
      {closed && (
        <span className={styles.pushRight}>
          <Pill tone={closed.outcome === "done" ? "done" : "skipped"}>{closed.outcome === "done" ? "Closed as done" : "Given up"}</Pill>
        </span>
      )}
    </div>
  );
}

/** The step the request is on: closed, a follow-up letter, waiting, or a step before sending (MOD-104). */
function StageStep({
  row,
  view,
  choices,
  stage,
  follow,
  busy,
  onStage,
  onFollow,
  onView,
  onAsked,
  onRights,
  onRemove,
  onClose,
}: {
  row: RequestRow;
  view: RequestView | null;
  choices: FreshChoices;
  stage: Stage;
  follow: FollowMode | null;
  busy: boolean;
  onStage: (stage: Stage) => void;
  onFollow: (mode: FollowMode | null) => void;
  onView: (next: RequestView) => void;
  onAsked: (next: RequestView) => void;
  onRights: (rights: RequestView["rights"], correction: string) => void;
  onRemove: () => void;
  onClose: () => void;
}) {
  const sent = Boolean(view?.sentOn);
  if (sent && view && view.follow.closed) {
    return (
      <ClosedStep
        view={view}
        onView={(next) => {
          onView(next);
          onFollow(openingFollow(next, today()));
        }}
        onAsked={onAsked}
        onRemove={onRemove}
      />
    );
  }
  if (sent && view && follow) return <FollowStep key={follow} view={view} mode={follow} onMode={onFollow} onView={onView} />;
  if (sent && view) return <WaitStep view={view} onView={onView} onFollow={onFollow} onClose={onClose} />;
  if (stage === "ask") return <AskStep row={row} view={view} {...choices} busy={busy} onNext={onRights} />;
  if (stage === "letter" && view) return <LetterStep view={view} onView={onView} onBack={() => onStage("ask")} onNext={() => onStage("send")} />;
  if (stage === "send" && view) return <SendStep view={view} onBack={() => onStage("letter")} onSent={onView} />;
  return null;
}
