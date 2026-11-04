import { useState } from "react";

import { commands, type RequestView, unwrap, useAction } from "@freeorbit/plugin-client";
import { Button, ErrorLine } from "@freeorbit/ui-kit";

import { StepHelp } from "../../StepHelp.tsx";
import { today } from "../today.ts";
import { DetailsForm } from "./DetailsForm.tsx";
import styles from "./Requests.module.css";

/** "your name" and "the address you use with them" as one sentence's subject. */
function blanksLine(blanks: string[]): string {
  const words = blanks.map((blank) => (blank.startsWith("your ") ? blank.replace("your ", "Your ") : blank));
  const joined = words.length > 1 ? `${words.slice(0, -1).join(", ")} and ${words.at(-1)}` : (words[0] ?? "");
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
  const { busy, error, run } = useAction();
  const byHand = view.law === null;
  const name = view.company.name;

  async function saveText() {
    if (text === view.letter) return;
    await run(async () => {
      onView(await unwrap(commands.downlinkSetLetter(view.id, text, today())));
    });
  }

  async function useTemplate() {
    await run(async () => {
      const saved = await unwrap(commands.downlinkSetLetter(view.id, null, today()));
      onView(saved);
      setText(saved.letter);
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
          {`The template is the wording the law asks for, filled in for ${name}. It asks only for what they need to find you, and it needs no reason for asking. Edit anything.`}
        </StepHelp>
      )}

      {!byHand && (
        <DetailsForm
          view={view}
          onSaved={(saved) => {
            onView(saved);
            if (!saved.edited) setText(saved.letter);
          }}
        />
      )}

      <div className={styles.letterHead}>
        <span className={styles.letterLabel}>The letter</span>
        <span className={styles.muted}>{byHand ? "Written by you" : view.edited ? "Edited by you" : "From the template"}</span>
        {!byHand && view.edited && (
          <button type="button" className={styles.link} disabled={busy} onClick={() => void useTemplate()}>
            Use the template
          </button>
        )}
      </div>
      <textarea
        className={styles.letter}
        aria-label="The letter"
        value={text}
        placeholder={byHand ? "Write your letter here, or paste one you wrote elsewhere." : undefined}
        disabled={busy}
        onChange={(event) => setText(event.target.value)}
        onBlur={() => void saveText()}
      />
      <p className={styles.faint}>
        {byHand
          ? "No due date is worked out for a request by hand, and no complaint is offered."
          : "The template's wording is what the law asks for. Your edits stay yours."}
      </p>
      <div className={styles.actions}>
        <span className={styles.muted}>
          {byHand ? (text.trim() ? "" : "The letter is empty.") : view.blanks.length ? blanksLine(view.blanks) : ""}
        </span>
        <Button disabled={busy} onClick={onBack}>
          Back
        </Button>
        <Button
          variant="primary"
          disabled={busy || !text.trim()}
          onClick={() =>
            void run(async () => {
              if (text !== view.letter) onView(await unwrap(commands.downlinkSetLetter(view.id, text, today())));
              onNext();
            })
          }
        >
          Next: send it
        </Button>
      </div>
      <ErrorLine text={error} />
    </div>
  );
}
