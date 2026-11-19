import { commands, type RequestView, REWORD_ACTION, unwrap, useAction } from "@freeorbit/plugin-client";
import { Button, ErrorLine, Icon, TextArea } from "@freeorbit/ui-kit";

import { StepHelp } from "../../../parts/StepHelp.tsx";
import { today } from "../../../text/today.ts";
import { askAbout, requestSubject, RightsAsk } from "../assistant.tsx";
import { DetailsForm } from "./DetailsForm.tsx";
import { RewordChoice } from "./RewordChoice.tsx";
import { useKeptLetter } from "./useKeptLetter.ts";
import { useReword, type Reword } from "./useReword.ts";
import styles from "../Requests.module.css";
import stepStyles from "./Letter.module.css";
import { blanksLine, moveNoteLine } from "./letterLines.ts";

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
  const { busy, error, setError, run } = useAction();
  const letter = useKeptLetter(view, onView, setError);
  const { text, setText, save, keep } = letter;
  const byHand = view.law === null;
  // DR-20: a reword waits beside the letter until the user takes it. With the assistant off, none is offered.
  const reword = useReword(view, setError);
  const reworded = reword.text;

  async function useTemplate() {
    await run(async () => {
      const saved = await unwrap(commands.downlinkSetLetter(view.id, null, today()));
      onView(saved);
      letter.replace(saved.letter);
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
    // A flex column, so the letter takes the room left (D-DR-063).
    <div className={styles.letterStep}>
      <LetterHelp byHand={byHand} name={view.company.name} />
      <RightsAsk id={view.id} step="letter" />

      <DetailsForm
        view={view}
        onSaved={(saved) => {
          onView(saved);
          if (!saved.edited) letter.replace(saved.letter);
        }}
      />
      {/* My own words stay after a move, with a note to check them (DR-02). */}
      {view.moveNote && (
        <p className={`${styles.note} ${stepStyles.moveNote}`} role="status">
          {moveNoteLine(view.moveNote)}
        </p>
      )}

      <LetterHead
        view={view}
        reworded={reworded}
        busy={busy}
        canReword={reword.can}
        rewording={reword.running}
        onTemplate={() => void useTemplate()}
        onReword={() => void run(() => askAbout(REWORD_ACTION, requestSubject(view.id)))}
      />
      <TextArea
        look="letter"
        className={styles.letter}
        aria-label="The letter"
        value={text}
        disabled={busy}
        onChange={(event) => setText(event.target.value)}
        onBlur={() => void keep(text)}
      />
      <LetterFoot
        reword={reword}
        byHand={byHand}
        busy={busy}
        note={view.blanks.length ? blanksLine(view.blanks) : text.trim() ? "" : "The letter is empty."}
        canSend={Boolean(text.trim())}
        onUse={(next) => void useReworded(next)}
        onKeep={() => void run(reword.end)}
        onTemplate={() => void useTemplate()}
        // A failed save stays on the step with its error, so the edit is not lost (ERR-015).
        onBack={() => void run(async () => (await save(text), onBack()))}
        onNext={() => void run(async () => (await save(text), onNext()))}
      />
      <ErrorLine text={error} />
    </div>
  );
}

/** The step's help strip: the letter the law asks for, or the plain letter for a request by hand. */
function LetterHelp({ byHand, name }: { byHand: boolean; name: string }) {
  return byHand ? (
    <StepHelp stepId="letter-by-hand" title="About a request by hand">
      Where you live is not covered in this version, so this is a plain letter that names no law, and there is no
      deadline. Edit anything, or write it the way your law asks. Downlink keeps it, its dates, and your notes.
    </StepHelp>
  ) : (
    <StepHelp stepId="letter" title="About the letter">
      {`The template is the wording the law asks for, filled in for ${name.endsWith(".") ? name.slice(0, -1) : name}. It asks only for what they need to find you, and it needs no reason for asking. Edit anything.`}
    </StepHelp>
  );
}

/** Below the letter: the reword's choice or a faint line on the wording, the reword's problem, and, with no reword waiting, the step's foot. */
function LetterFoot({
  reword,
  byHand,
  busy,
  note,
  canSend,
  onUse,
  onKeep,
  onTemplate,
  onBack,
  onNext,
}: {
  reword: Reword;
  byHand: boolean;
  busy: boolean;
  note: string;
  canSend: boolean;
  onUse: (reworded: string) => void;
  onKeep: () => void;
  onTemplate: () => void;
  onBack: () => void;
  onNext: () => void;
}) {
  const reworded = reword.text;
  return (
    <>
      {reworded ? (
        <RewordChoice
          check={reword.check}
          placeholders={reword.placeholders}
          busy={busy}
          onUse={() => onUse(reworded)}
          onKeep={onKeep}
          onTemplate={onTemplate}
        />
      ) : (
        <p className={styles.faint}>
          {byHand
            ? "No due date is worked out for a request by hand, and no complaint is offered."
            : "The template's wording is what the law asks for. Your edits stay yours."}
        </p>
      )}
      <ErrorLine text={reword.problem} />
      {!reworded && <LetterActions note={note} busy={busy} canSend={canSend} onBack={onBack} onNext={onNext} />}
    </>
  );
}

/** The step's foot: what is still blank, Back, and Next: send it. */
function LetterActions({
  note,
  busy,
  canSend,
  onBack,
  onNext,
}: {
  note: string;
  busy: boolean;
  canSend: boolean;
  onBack: () => void;
  onNext: () => void;
}) {
  return (
    <div className={styles.actions}>
      <span className={styles.muted}>{note}</span>
      <Button disabled={busy} onClick={onBack}>
        Back
      </Button>
      <Button variant="primary" disabled={busy || !canSend} onClick={onNext}>
        Next: send it
        <Icon name="next" size="small" />
      </Button>
    </div>
  );
}

/** Above the letter: the reword beside it, and what the letter is, with Use the template and Reword. */
function LetterHead({
  view,
  reworded,
  busy,
  canReword,
  rewording,
  onTemplate,
  onReword,
}: {
  view: RequestView;
  reworded: string | null;
  busy: boolean;
  canReword: boolean;
  rewording: boolean;
  onTemplate: () => void;
  onReword: () => void;
}) {
  const byHand = view.law === null;
  return (
    <>
      {reworded && (
        <div className={stepStyles.compare}>
          <span className={styles.letterLabel}>Reworded</span>
          <TextArea className={styles.letter} aria-label="The reworded letter" value={reworded} readOnly look="letter" />
        </div>
      )}
      <div className={styles.letterHead}>
        <span className={styles.letterLabel}>{reworded ? "Yours" : "The letter"}</span>
        {!reworded && (
          <span className={styles.muted}>{view.edited ? "Edited by you" : byHand ? "The plain letter" : "From the template"}</span>
        )}
        {view.edited && !reworded && (
          <Button variant="text" size="small" disabled={busy} onClick={onTemplate}>
            Use the template
          </Button>
        )}
        {canReword && !reworded && (
          <span className={styles.pushRight}>
            <Button disabled={busy || rewording} onClick={onReword}>
              <Icon name="assistant" />
              {rewording ? "Rewording…" : "Reword"}
            </Button>
          </span>
        )}
      </div>
    </>
  );
}
