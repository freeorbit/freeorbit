import { useEffect, useState } from "react";

import { commands } from "./bindings";

const OPEN_EVENT = "dealphabet:open-assistant";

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
 * The assistant tools a plugin can offer now. Empty with the assistant off, so
 * a page with none shows no assistant control.
 */
export function useAssistantTools(pluginId: string): string[] {
  const [tools, setTools] = useState<string[]>([]);
  useEffect(() => {
    let gone = false;
    void commands.assistantTools(pluginId).then((result) => {
      if (!gone && result.status === "ok") setTools(result.data);
    });
    return () => {
      gone = true;
    };
  }, [pluginId]);
  return tools;
}
