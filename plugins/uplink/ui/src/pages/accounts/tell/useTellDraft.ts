import { useEffect, useRef, useState } from "react";

import {
  commands,
  DRAFT_ACTION,
  unwrap,
  useAssistantActions,
  useLive,
  pluginChat,
  type TellMessage,
} from "@freeorbit/plugin-client";

import { PLUGIN } from "../../../plugin.ts";
import { draftLine } from "./tellParts.ts";

/** What the draft hand-off needs from the Tell tab: its action runner, its error line, and its state. */
interface DraftHost {
  act: (action: () => Promise<unknown>) => Promise<boolean>;
  setError: (error: string | null) => void;
  setMessage: (message: TellMessage) => void;
  setBody: (body: string | null) => void;
}

/** The assistant's draft of the Tell message: whether it can draft, where the draft is written, and taking it once whole. */
export function useTellDraft({ act, setError, setMessage, setBody }: DraftHost) {
  const canDraft = useAssistantActions(PLUGIN).includes(DRAFT_ACTION);
  const [drafting, setDrafting] = useState(false);
  const [whereDraftGoes, setWhereDraftGoes] = useState("");
  const taking = useRef(false);

  useEffect(() => {
    if (!canDraft) return;
    void unwrap(commands.assistantPanel(PLUGIN))
      .then((panel) => setWhereDraftGoes(draftLine(panel.onThisComputer, panel.server, panel.encrypted)))
      .catch(() => setWhereDraftGoes(""));
  }, [canDraft]);

  // The draft takes the box only when it is whole, even if the user left the
  // tab while it was written. Then the body is the user's to edit (GM-30).
  useLive(() => unwrap(commands.assistantDraft(PLUGIN)), pluginChat(PLUGIN), {
    onData: (draft) => {
      setDrafting(draft.running);
      if (taking.current || (!draft.text && !draft.problem)) return;
      taking.current = true;
      void act(async () => {
        try {
          if (draft.text) {
            setMessage(await unwrap(commands.uplinkTellUseDraft(draft.text)));
            setBody(null);
          } else {
            setError(draft.problem);
          }
          await unwrap(commands.clearAssistantDraft(PLUGIN));
        } finally {
          taking.current = false;
        }
      });
    },
  }, canDraft);

  return { canDraft, drafting, setDrafting, whereDraftGoes };
}
