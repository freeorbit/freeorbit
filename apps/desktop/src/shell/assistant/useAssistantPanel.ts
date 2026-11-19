import { useCallback, useEffect, useState } from "react";

import {
  commands,
  onOpenAssistant,
  unwrap,
  useLive,
  pluginChat,
  SETTINGS,
  JOBS,
  type AssistantPanel as PanelState,
  type ChatState,
  type DraftState,
} from "@freeorbit/plugin-client";

const NO_CHAT: ChatState = { lines: [], replying: false, problem: null, topic: null, proposal: null, freshFrom: null };

/**
 * What the assistant panel shows for one plugin, and the reads that keep it
 * current, on change events: the panel, the chat, a rewriting topic's draft, and a download
 * started here (MOD-095). A new plugin starts clean, and `reset` clears the
 * panel's own fields too (ERR-021).
 */
export function useAssistantPanel(pluginId: string | null, setError: (text: string | null) => void, reset: () => void) {
  const [panel, setPanel] = useState<PanelState | null>(null);
  const [chat, setChat] = useState<ChatState>(NO_CHAT);
  const [draft, setDraft] = useState<DraftState | null>(null);
  const [downloading, setDownloading] = useState(false);

  const load = useCallback(async () => {
    if (!pluginId) return;
    setPanel(await unwrap(commands.assistantPanel(pluginId)));
  }, [pluginId]);

  useEffect(() => {
    setPanel(null);
    setChat(NO_CHAT);
    setDraft(null);
    reset();
    load().catch(() => setError("The assistant could not be reached."));
  }, [load, setError, reset]);

  // A reply's words arrive as they come, not at the next poll (PERF-006).
  useLive(
    () => unwrap(commands.chatState(pluginId ?? "")),
    pluginChat(pluginId ?? ""),
    { onData: setChat },
    pluginId !== null,
  );

  // A topic that rewrites follows its draft, as the plugin's page does.
  const rewrites = Boolean(chat.topic?.rewrites);
  useLive(
    () => unwrap(commands.assistantDraft(pluginId ?? "")),
    pluginChat(pluginId ?? ""),
    { onData: setDraft },
    pluginId !== null && rewrites,
  );

  // A control on the page asked: show its topic now, not at the next read.
  useEffect(
    () =>
      onOpenAssistant(() => {
        if (pluginId) void unwrap(commands.chatState(pluginId)).then(setChat, () => undefined);
      }),
    [pluginId],
  );

  // A download started here ends with a model to choose.
  useLive(
    () => unwrap(commands.modelStatus()),
    [SETTINGS, JOBS],
    {
      onData: (status) => {
        if (status.download === null || status.download.failed) {
          setDownloading(false);
          void load();
        }
      },
    },
    downloading,
  );

  return { panel, chat, setChat, draft, setDraft, rewrites, downloading, setDownloading, load };
}
