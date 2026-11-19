import { useEffect, useRef, useState } from "react";

import {
  commands,
  DRAFT_ACTION,
  errorText,
  unwrap,
  useAction,
  useAssistantActions,
  copyText,
  useLive,
  pluginChat,
  JOBS,
  type Tell,
  type Watch,
} from "@freeorbit/plugin-client";

import { PLUGIN } from "../../../plugin.ts";
import { draftLine } from "./tellParts.ts";

/**
 * The tables `tell::state` reads: the people, picks, message, and results,
 * the archive's counts, the setup and sign-in, and the approved mail server.
 * A scan's or a move's writes touch none of them, so they no longer re-read
 * every contact (PERF-030). The Uplink test
 * `the_tell_tab_watches_every_table_its_read_uses` reads this list (MOD-240).
 */
const TELL_READS: Watch[] = [
  {
    plugin: PLUGIN,
    tables: [
      "contact",
      "tell_pick",
      "tell_message",
      "tell_result",
      "tell_done",
      "takeout_owner",
      "takeout_summary",
      "archive_extras",
      "gmail_imap_account",
      "provider_pick",
      "new_address",
      "imap_account",
    ],
  },
  { plugin: "app", tables: ["approved_host"] },
];

/** The Tell tab's state and what can be done to it. Nothing here sends without `send`. */
export function useTell(onChange: (tell: Tell) => void) {
  const [tell, setTell] = useState<Tell | null>(null);
  const { busy, error, setError, run: act } = useAction();
  const [confirming, setConfirming] = useState(false);
  const [showResults, setShowResults] = useState(false);
  const [search, setSearch] = useState("");
  const [subject, setSubject] = useState<string | null>(null);
  const [body, setBody] = useState<string | null>(null);
  const [copied, setCopied] = useState<string | null>(null);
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
            update(await unwrap(commands.uplinkTellUseDraft(draft.text)));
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

  function update(next: Tell) {
    setTell(next);
    onChange(next);
  }

  // Job progress matters only while this tab's send runs (PERF-030).
  useLive(() => unwrap(commands.uplinkTellState()), tell?.sending ? [...TELL_READS, JOBS] : TELL_READS, {
    onData: (next) => {
      update(next);
      if (next.people.some((p) => p.picked && p.outcome === "failed")) setShowResults(true);
    },
    onError: (err) => setError(errorText(err)),
  });

  const run = (action: () => Promise<Tell>) => act(async () => update(await action()));
  const subjectNow = subject ?? tell?.subject ?? "";
  const bodyNow = body ?? tell?.body ?? "";

  function saveMessage() {
    if (subject === null && body === null) return;
    void run(() => unwrap(commands.uplinkTellMessage(subjectNow, bodyNow)));
  }

  // "I sent it" keeps the message as edited, even if its box was never left (E2E-040).
  const markTold = () =>
    void run(async () => {
      if (subject !== null || body !== null) await unwrap(commands.uplinkTellMessage(subjectNow, bodyNow));
      return unwrap(commands.uplinkTellTold());
    });

  const draft = () =>
    void act(async () => {
      update(await unwrap(commands.uplinkTellMessage(subjectNow, bodyNow)));
      setBody(null);
      await unwrap(commands.startAssistantDraft(PLUGIN, DRAFT_ACTION));
      setDrafting(true);
    });

  const backToTemplate = () =>
    void act(async () => {
      update(await unwrap(commands.uplinkTellUseTemplate()));
      setBody(null);
    });

  async function copy(label: string, text: string) {
    if (await copyText(text)) {
      setCopied(label);
      window.setTimeout(() => setCopied(null), 2000);
    } else {
      setError("Could not copy. Select the text and copy it yourself.");
    }
  }

  function send() {
    if (!tell?.server) return;
    setConfirming(false);
    setShowResults(true);
    void run(() => unwrap(commands.uplinkTellSend(tell.server!, tell.port)));
  }

  return {
    tell,
    busy,
    error,
    canDraft,
    drafting,
    whereDraftGoes,
    confirming,
    setConfirming,
    showResults,
    setShowResults,
    search,
    setSearch,
    subject: subjectNow,
    setSubject,
    body: bodyNow,
    setBody,
    copied,
    run,
    saveMessage,
    markTold,
    draft,
    backToTemplate,
    copy,
    send,
  };
}
