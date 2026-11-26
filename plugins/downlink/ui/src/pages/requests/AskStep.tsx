import { useEffect, useState } from "react";

import { commands, errorText, type NewChoices, type RequestRow, type RequestView, type RightId, unwrap } from "@freeorbit/plugin-client";
import { Button, Checkbox, ErrorLine, SectionLabel, SuggestedMark, TextArea } from "@freeorbit/ui-kit";

import { StepHelp } from "../../parts/StepHelp.tsx";
import { RightsAsk } from "./assistant.tsx";
import styles from "./Requests.module.css";

/** A request not started yet takes its law and choices from where the user lives. */
export type FreshChoices = { fresh: NewChoices | null; loadError: string | null };

/** Loads the choices a request not started yet offers; nothing once it has a view. */
export function useNewChoices(view: RequestView | null): FreshChoices {
  const [fresh, setFresh] = useState<NewChoices | null>(null);
  const [loadError, setLoadError] = useState<string | null>(null);
  useEffect(() => {
    if (view) return;
    let gone = false;
    void unwrap(commands.downlinkNewChoices())
      .then((next) => {
        if (!gone) setFresh(next);
      })
      .catch((err) => {
        if (!gone) setLoadError(errorText(err));
      });
    return () => {
      gone = true;
    };
  }, [view]);
  return { fresh, loadError };
}

/** Choose what to ask for, each with what it gets and what it does not (DR-06). */
export function AskStep({
  row,
  view,
  fresh,
  loadError,
  busy,
  onNext,
}: {
  row: RequestRow;
  view: RequestView | null;
  busy: boolean;
  onNext: (rights: RightId[], correction: string) => void;
} & FreshChoices) {
  // A copy is ticked to start with, as it is suggested first (DR-06, E2E-018).
  const [picked, setRights] = useState<RightId[]>(view?.rights.length ? view.rights : ["access"]);
  const [correction, setCorrection] = useState(view?.correction ?? "");
  const choices = view?.choices ?? fresh?.choices ?? [];
  const rights = picked.filter((id) => choices.some((choice) => choice.id === id));
  const law = view ? view.law : (fresh?.law ?? null);
  const correcting = rights.includes("correction");
  const ready = rights.length > 0 && (!correcting || correction.trim().length > 0);
  const name = row.company.name;
  const articles = choices.filter((choice) => choice.article).map((choice) => `${choice.label.toLowerCase()} (article ${choice.article})`);

  // The rights stay in the order the law lists them, which is the order a letter names them.
  function toggle(id: RightId) {
    setRights((current) =>
      choices.map((choice) => choice.id).filter((each) => (each === id ? !current.includes(id) : current.includes(each))),
    );
  }

  return (
    <div className={styles.stepFill}>
      <StepHelp stepId="ask" title="About choosing what to ask">
        {articles.length
          ? `Each choice rests on a right in the ${law}: ${articles.join(", ")}. They go in one letter. A copy first shows what the company holds before you ask for anything else.`
          : "Choose what you want from the company. They go in one letter. A copy first shows what the company holds before you ask for anything else."}
      </StepHelp>
      {view && <RightsAsk id={view.id} step="ask" />}
      <div className={styles.sectionTop}>
        <SectionLabel>What do you want from {name}?</SectionLabel>
      </div>
      {choices.length === 0 && !loadError && <p className={styles.muted}>Loading the choices…</p>}
      <ErrorLine text={loadError} />
      <ul className={styles.choices}>
        {choices.map((choice) => (
          <li key={choice.id}>
            <label className={styles.choice}>
              <Checkbox checked={rights.includes(choice.id)} disabled={busy} onChange={() => toggle(choice.id)} />
              <span className={styles.grow}>
                <span className={styles.choiceTitle}>
                  {choice.label}
                  {choice.id === "access" && (
                    <span className={styles.accent}>
                      {" "}
                      <SuggestedMark>Suggested first</SuggestedMark>
                    </span>
                  )}
                </span>
                <span className={styles.detail}>
                  {choice.id === "correction" ? choice.doesNot : `${choice.gets} ${choice.doesNot}`}
                </span>
              </span>
            </label>
            {choice.id === "correction" && correcting && (
              <TextArea
                className={styles.correction}
                rows={2}
                value={correction}
                aria-label="What is wrong, and what it should say"
                placeholder="What is wrong, and what it should say"
                onChange={(event) => setCorrection(event.target.value)}
              />
            )}
          </li>
        ))}
      </ul>
      <div className={styles.actions}>
        <span className={styles.muted}>You can make another request to {name} later, with its own dates.</span>
        <Button variant="primary" disabled={busy || !ready} onClick={() => onNext(rights, correction)}>
          Write the letter
        </Button>
      </div>
    </div>
  );
}
