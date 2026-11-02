import { useEffect, useState } from "react";

import { commands } from "./bindings";

const OPEN_EVENT = "dealphabet:open-assistant";

const SAVED_EVENT = "dealphabet:assistant-saved";

/** Tell a plugin's page that the panel saved a proposal. */
export function notifyAssistantSaved(): void {
  window.dispatchEvent(new Event(SAVED_EVENT));
}

/** Run `handler` when the panel saves a proposal. Returns how to stop. */
export function onAssistantSaved(handler: () => void): () => void {
  window.addEventListener(SAVED_EVENT, handler);
  return () => window.removeEventListener(SAVED_EVENT, handler);
}

/** Open the assistant panel, from a control on a plugin's page. */
export function openAssistantPanel(): void {
  window.dispatchEvent(new Event(OPEN_EVENT));
}

/** Run `handler` when a page asks for the panel. Returns how to stop. */
export function onOpenAssistant(handler: () => void): () => void {
  window.addEventListener(OPEN_EVENT, handler);
  return () => window.removeEventListener(OPEN_EVENT, handler);
}

/**
 * The assistant actions a plugin can offer now. Empty with the assistant off, so
 * a page with none shows no assistant control.
 */
export function useAssistantActions(pluginId: string): string[] {
  const [tools, setTools] = useState<string[]>([]);
  useEffect(() => {
    let gone = false;
    void commands.assistantActions(pluginId).then((result) => {
      if (!gone && result.status === "ok") setTools(result.data);
    });
    return () => {
      gone = true;
    };
  }, [pluginId]);
  return tools;
}
