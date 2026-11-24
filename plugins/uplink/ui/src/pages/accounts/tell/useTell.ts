import { useEffect, useState } from "react";

import {
  commands,
  DRAFT_ACTION,
  unwrap,
  useAction,
  copyText,
  useLiveLoad,
  JOBS,
  type Tell,
  type TellMessage,
  type Watch,
} from "@freeorbit/plugin-client";

import { PLUGIN } from "../../../plugin.ts";
import { useTellDraft } from "./useTellDraft.ts";
import { useTellPicks } from "./useTellPicks.ts";
import { useTellSend } from "./useTellSend.ts";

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
      "contact_email",
      "tell_pick",
      "tell_message",
      "tell_result",
      "tell_done",
      "takeout_owner",
      "takeout_summary",
      "extra_archive",
      "gmail_imap_account",
      "provider_pick",
      "new_address",
      "imap_account",
    ],
  },
  { plugin: "app", tables: ["approved_host"] },
];

/**
 * The Tell tab's state and what can be done to it: the picks, the message, and copying, with the
 * assistant's draft from `useTellDraft` and sending from `useTellSend`. A read's error is
 * `loadError`, apart from an action's `error` (ERR-086).
 */
export function useTell() {
  const [tell, setTell] = useState<Tell | null>(null);
  const { busy, error, setError, run: act } = useAction();
  const [search, setSearch] = useState("");
  const [subject, setSubject] = useState<string | null>(null);
  const [body, setBody] = useState<string | null>(null);
  const [copied, setCopied] = useState<string | null>(null);
  // A message command answers with the message alone, laid over the state (PERF-076).
  const setMessage = (message: TellMessage) => setTell((current) => current && { ...current, ...message });
  const { canDraft, drafting, setDrafting, whereDraftGoes } = useTellDraft({ act, setError, setMessage, setBody });

  const run = (action: () => Promise<Tell>) => act(async () => setTell(await action()));
  const sending = useTellSend(tell, run);

  const picks = useTellPicks(setTell, setError);
  const { pick, readStarts, settle } = picks;

  // Job progress matters only while this tab's send runs (PERF-030).
  const { loadError, retry } = useLiveLoad(
    async () => {
      const written = readStarts();
      return { next: await unwrap(commands.uplinkTellState()), written };
    },
    tell?.sending ? [...TELL_READS, JOBS] : TELL_READS,
    ({ next, written }) => {
      const shown = settle(next, written);
      setTell(shown);
      sending.onRead(shown);
    },
  );
  // A refused tick reads the state again; set after render, not during it (ERR-089).
  useEffect(() => {
    picks.retry.current = retry;
  }, [picks.retry, retry]);

  const subjectNow = subject ?? tell?.subject ?? "";
  const bodyNow = body ?? tell?.body ?? "";

  function saveMessage() {
    if (subject === null && body === null) return;
    void act(async () => setMessage(await unwrap(commands.uplinkTellMessage(subjectNow, bodyNow))));
  }

  // "I sent it" keeps the message as edited, even if its box was never left (E2E-040).
  const markTold = () =>
    void run(async () => {
      if (subject !== null || body !== null) await unwrap(commands.uplinkTellMessage(subjectNow, bodyNow));
      return unwrap(commands.uplinkTellTold());
    });

  const draft = () =>
    void act(async () => {
      setMessage(await unwrap(commands.uplinkTellMessage(subjectNow, bodyNow)));
      setBody(null);
      await unwrap(commands.startAssistantDraft(PLUGIN, DRAFT_ACTION));
      setDrafting(true);
    });

  const backToTemplate = () =>
    void act(async () => {
      setMessage(await unwrap(commands.uplinkTellUseTemplate()));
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

  return {
    tell,
    busy,
    error,
    loadError,
    canDraft,
    drafting,
    whereDraftGoes,
    ...sending,
    send: () => void sending.send(),
    search,
    setSearch,
    subject: subjectNow,
    setSubject,
    body: bodyNow,
    setBody,
    copied,
    run,
    pick,
    retry,
    saveMessage,
    markTold,
    draft,
    backToTemplate,
    copy,
  };
}
