import { useRef, useState } from "react";

import { commands, unwrap, type Tell } from "@freeorbit/plugin-client";

import { resultsAfterRead } from "./tellStatus.ts";

/**
 * Sending from the Tell tab: the confirmation, and whether Results is open.
 * Results opens on the tab's first read when anyone has failed, and once the
 * backend takes a send. A later read leaves the tab where the user put it
 * (ERR-084), and a send the backend refuses keeps the tab, with its error
 * under the message or on Results (ERR-085).
 */
export function useTellSend(tell: Tell | null, run: (action: () => Promise<Tell>) => Promise<boolean>) {
  const [confirming, setConfirming] = useState(false);
  const [showResults, setShowResults] = useState(false);
  const firstRead = useRef(true);

  function onRead(next: Tell) {
    const first = firstRead.current;
    firstRead.current = false;
    setShowResults((open) => resultsAfterRead(open, first, next.people));
  }

  async function send() {
    if (!tell?.server) return;
    const { server, port } = tell;
    setConfirming(false);
    if (await run(() => unwrap(commands.uplinkTellSend(server, port)))) setShowResults(true);
  }

  return { confirming, setConfirming, showResults, setShowResults, onRead, send };
}
