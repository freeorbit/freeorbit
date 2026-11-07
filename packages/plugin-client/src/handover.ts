import { useEffect, useState } from "react";

import { commands, type HandoverTarget } from "./bindings";

const OPEN_EVENT = "freeorbit:open-handover";

const SENT_EVENT = "freeorbit:handover-sent";

/** Which hand-over to open: from this plugin, to another, of one kind (APP-37). */
export interface HandoverRequest {
  from: string;
  to: string;
  kind: string;
}

/** What one approved hand-over sent, for the sending page's line. */
export interface HandoverDone extends HandoverRequest {
  /** The receiver's name, from core's offer. */
  toName: string;
  sent: number;
  /** The page's today, `YYYY-MM-DD`. */
  day: string;
}

/** Open the app's hand-over dialog, from a control on a plugin's page. */
export function openHandover(request: HandoverRequest): void {
  window.dispatchEvent(new CustomEvent<HandoverRequest>(OPEN_EVENT, { detail: request }));
}

/** Run `handler` when a page asks for the dialog. Returns how to stop. */
export function onOpenHandover(handler: (request: HandoverRequest) => void): () => void {
  const listener = (event: Event) => handler((event as CustomEvent<HandoverRequest>).detail);
  window.addEventListener(OPEN_EVENT, listener);
  return () => window.removeEventListener(OPEN_EVENT, listener);
}

/** Tell the sending page that a hand-over went. */
export function notifyHandoverSent(done: HandoverDone): void {
  window.dispatchEvent(new CustomEvent<HandoverDone>(SENT_EVENT, { detail: done }));
}

/** Run `handler` when a hand-over went. Returns how to stop. */
export function onHandoverSent(handler: (done: HandoverDone) => void): () => void {
  const listener = (event: Event) => handler((event as CustomEvent<HandoverDone>).detail);
  window.addEventListener(SENT_EVENT, listener);
  return () => window.removeEventListener(SENT_EVENT, listener);
}

/**
 * The plugins this one can hand a list to now. Empty while none is installed
 * and on, so a page with none shows no control.
 */
export function useHandoverTargets(pluginId: string): HandoverTarget[] {
  const [targets, setTargets] = useState<HandoverTarget[]>([]);
  useEffect(() => {
    let gone = false;
    void commands.handoverTargets(pluginId).then((result) => {
      if (!gone && result.status === "ok") setTargets(result.data);
    });
    return () => {
      gone = true;
    };
  }, [pluginId]);
  return targets;
}
