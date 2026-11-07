import { useEffect, useRef, useState } from "react";

import { commands, errorText, type RequestView, REWORD_ACTION, unwrap, useAction } from "@freeorbit/plugin-client";
import { Button, Icon, ErrorLine, TextArea } from "@freeorbit/ui-kit";

import { StepHelp } from "../../StepHelp.tsx";
import { today } from "../today.ts";
import { askAbout, requestSubject, RightsAsk } from "./assistant.tsx";
import { DetailsForm } from "./DetailsForm.tsx";
import { keepLetter } from "./keepLetter.ts";
import { RewordChoice } from "./RewordChoice.tsx";
import { useReword } from "./useReword.ts";
import styles from "./Requests.module.css";
import { joinAnd } from "@freeorbit/ui-kit/format";

/** "your name" and "the address you use with them" as one sentence's subject. */
function blanksLine(blanks: string[]): string {
  const words = blanks.map((blank) => (blank.startsWith("your ") ? blank.replace("your ", "Your ") : blank));
  const joined = joinAnd(words);
  const subject = joined.charAt(0).toUpperCase() + joined.slice(1);
  return `${subject} ${blanks.length > 1 ? "are" : "is"} still blank. You can send without ${blanks.length > 1 ? "them" : "it"}.`;
}

/** The letter, filled in from the template, and the details it needs (DR-07). */
export function LetterStep({
  view,
  onView,
  onBack,
  onNext,
}: {
  view: RequestView;
  onView: (next: RequestView) => void;
  onBack: () => void;
  onNext: () => void;
}) {
  const [text, setText] = useState(view.letter);
  const { busy, error, setError, run } = useAction();
  const byHand = view.law === null;
  // DR-20: a reword waits beside the letter until the user takes it. With the assistant off, none is offered.
  const reword = useReword(view, setError);
  const reworded = reword.text;
  const name = view.company.name;
  // The letter as last kept, and as typed now, so leaving the step any way keeps it (E2E-003).
  const kept = useRef(view.letter);
  const typed = useRef(text);
  const mounted = useRef(true);
  typed.current = text;

  // Save the letter if it changed. A failure is thrown, and the next keep tries again.
  async function save(next: string) {
    await keepLetter(kept, next, async (letter) => {
      const saved = await unwrap(commands.downlinkSetLetter(view.id, letter, today()));
      if (mounted.current) onView(saved);
    });
  }

  // Keep quietly, showing a failure in the error line.
  async function keep(next: string) {
    try {
      await save(next);
    } catch (err) {
      if (mounted.current) setError(errorText(err));
    }
  }

  // Keep the letter shortly after typing stops, as the details are kept.
  useEffect(() => {
    const wait = setTimeout(() => void keep(text), 500);
    return () => clearTimeout(wait);
  }, [text]);

  // Leaving for another company or step keeps what was typed; the page it leaves for loads its own.
  useEffect(() => {
    mounted.current = true;
    return () => {
      mounted.current = false;
      void keep(typed.current);
    };
  }, []);

  async function useTemplate() {
    await run(async () => {
      const saved = await unwrap(commands.downlinkSetLetter(view.id, null, today()));
      kept.current = saved.letter;
      onView(saved);
      setText(saved.letter);
      await reword.end();
    });
  }

  async function useReworded(next: string) {
    await run(async () => {
      setText(next);
      await save(next);
      await reword.end();
    });
  }

  return (
    <div>
      {byHand ? (
        <StepHelp stepId="letter-by-hand" title="About a request by hand">
          Where you live is not covered in this version, so there is no template and no deadline. Write the letter the way
          your law asks. Downlink keeps it, its dates, and your notes.
        </StepHelp>
      ) : (
        <StepHelp stepId="letter" title="About the letter">
          {`The template is the wording the law asks for, filled in for ${name.endsWith(".") ? name.slice(0, -1) : name}. It asks only for what they need to find you, and it needs no reason for asking. Edit anything.`}
        </StepHelp>
      )}
      <RightsAsk id={view.id} step="letter" />

      {!byHand && (
        <DetailsForm
          view={view}
          onSaved={(saved) => {
            onView(saved);
            if (!saved.edited) {
              kept.current = saved.letter;
              setText(saved.letter);
            }
          }}
        />
      )}

      {reworded && (
        <div className={styles.compare}>
          <span className={styles.letterLabel}>Reworded</span>
          <TextArea className={styles.letter} aria-label="The reworded letter" value={reworded} readOnly look="letter" />
        </div>
      )}
      <div className={styles.letterHead}>
        <span className={styles.letterLabel}>{reworded ? "Yours" : "The letter"}</span>
        {!reworded && (
          <span className={styles.muted}>{byHand ? "Written by you" : view.edited ? "Edited by you" : "From the template"}</span>
        )}
        {!byHand && view.edited && !reworded && (
          <button type="button" className={styles.link} disabled={busy} onClick={() => void useTemplate()}>
            Use the template
          </button>
        )}
        {reword.can && !reworded && (
          <span className={styles.pushRight}>
            <Button
              disabled={busy || reword.running}
              onClick={() => void run(() => askAbout(REWORD_ACTION, requestSubject(view.id)))}
            >
              <Icon name="assistant" />
              {reword.running ? "Rewording…" : "Reword"}
            </Button>
          </span>
        )}
      </div>
      <TextArea
        look="letter"
        className={styles.letter}
        aria-label="The letter"
        value={text}
        placeholder={byHand ? "Write your letter here, or paste one you wrote elsewhere." : undefined}
        disabled={busy}
        onChange={(event) => setText(event.target.value)}
        onBlur={() => void keep(text)}
      />
      {reworded ? (
        <RewordChoice
          check={reword.check}
          busy={busy}
          onUse={() => void useReworded(reworded)}
          onKeep={() => void run(reword.end)}
          onTemplate={() => void useTemplate()}
        />
      ) : (
        <p className={styles.faint}>
          {byHand
            ? "No due date is worked out for a request by hand, and no complaint is offered."
            : "The template's wording is what the law asks for. Your edits stay yours."}
        </p>
      )}
      <ErrorLine text={reword.problem} />
      {!reworded && <div className={styles.actions}>
        <span className={styles.muted}>
          {byHand ? (text.trim() ? "" : "The letter is empty.") : view.blanks.length ? blanksLine(view.blanks) : ""}
        </span>
        <Button
          disabled={busy}
          onClick={() =>
            // A failed save stays on the step with its error, so the edit is not lost (ERR-015).
            void run(async () => {
              await save(text);
              onBack();
            })
          }
        >
          Back
        </Button>
        <Button
          variant="primary"
          disabled={busy || !text.trim()}
          onClick={() =>
            void run(async () => {
              await save(text);
              onNext();
            })
          }
        >
          Next: send it
          <Icon name="next" size="small" />
        </Button>
      </div>}
      <ErrorLine text={error} />
    </div>
  );
}
