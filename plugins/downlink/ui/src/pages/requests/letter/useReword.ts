import { useEffect, useState } from "react";

import {
  commands,
  type DraftState,
  errorText,
  type LetterCheck,
  type PlaceholderChange,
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
  /** The details it dropped, added, or changed (DR-20.8). */
  placeholders: PlaceholderChange[];
  problem: string | null;
  /** Forget the reworded letter, once it is taken or turned down. */
  end: () => Promise<void>;
};

/** Follow this request's reword, and check it against the template's required lines before the user takes it. */
export function useReword(view: RequestView, onError: (text: string) => void): Reword {
  // Personal details go to the assistant as placeholders (D-DR-039), so Reword is offered with them filled in.
  const can = useAssistantActions(PLUGIN).includes(REWORD_ACTION) && view.law !== null;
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

  const placeholders = text ? (draft?.placeholders ?? []) : [];
  return { can, running: Boolean(draft?.running), text, check, placeholders, problem: draft?.problem ?? null, end };
}
