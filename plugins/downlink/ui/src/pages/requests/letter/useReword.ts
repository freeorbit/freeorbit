import { useEffect, useState } from "react";

import {
  commands,
  type DraftState,
  errorText,
  type LetterCheck,
  type RequestView,
  REWORD_ACTION,
  unwrap,
  useAssistantActions,
  usePolled,
} from "@freeorbit/plugin-client";

import { PLUGIN } from "../../../plugin.ts";
import { today } from "../../../text/today.ts";
import { draftFor } from "./reword.ts";

/** What the letter step needs to show and settle a reword (DR-20). */
export type Reword = {
  /** The assistant offers a reword of this letter. False with the assistant off, or for a request by hand. */
  can: boolean;
  /** A reword for this request is being written. */
  running: boolean;
  /** The reworded letter, once written, waiting beside the user's own. */
  text: string | null;
  /** What the reworded letter no longer names, once checked. */
  check: LetterCheck | null;
  problem: string | null;
  /** Forget the reworded letter, once it is taken or turned down. */
  end: () => Promise<void>;
};

/** Follow this request's reword, and check it against the template's required lines before the user takes it. */
export function useReword(view: RequestView, onError: (text: string) => void): Reword {
  // Until 38h3 masks them, Reword waits while personal details are filled in (SEC-086).
  const blank = [view.details.name, view.details.account, view.details.reference].every((v) => v.trim() === "");
  const can = useAssistantActions(PLUGIN).includes(REWORD_ACTION) && view.law !== null && blank;
  const [draft, setDraft] = useState<DraftState | null>(null);
  const [check, setCheck] = useState<LetterCheck | null>(null);
  usePolled(
    () => unwrap(commands.assistantDraft(PLUGIN)),
    (last) => (last?.running ? 500 : 2000),
    { onData: (next) => setDraft(draftFor(next, view.id)) },
    can,
  );
  const text = draft && !draft.running ? (draft.text ?? null) : null;

  useEffect(() => {
    setCheck(null);
    if (!text) return;
    let gone = false;
    unwrap(commands.downlinkCheckLetter(view.id, text, today())).then(
      (next) => !gone && setCheck(next),
      (err) => !gone && onError(errorText(err)),
    );
    return () => {
      gone = true;
    };
  }, [text, view.id]);

  async function end() {
    await unwrap(commands.clearAssistantDraft(PLUGIN));
    setDraft(null);
  }

  return { can, running: Boolean(draft?.running), text, check, problem: draft?.problem ?? null, end };
}
