// The yearly support card and About's Support group (APP-47, D-APP-104).
// Whether the card shows is decided by the core on this computer. Both read it
// live, so a change from either, a job finishing, or the month passing shows
// in the other without a reload (MOD-388).

import { useState } from "react";

import { commands, SETTINGS, unwrap, useAction, useLiveLoad, type SupportState } from "@freeorbit/plugin-client";

export { SUPPORT_LINKS } from "./supportLinks.ts";

/** The card's state, read live, and a change that shows its own error (ERR-098). */
export function useSupport() {
  const [state, setState] = useState<SupportState | null>(null);
  const { loadError, retry } = useLiveLoad(() => unwrap(commands.supportState()), SETTINGS, setState);
  const { busy, error, run } = useAction();
  // Every support command answers with the new state, as supportState does.
  const change = (action: () => ReturnType<typeof commands.supportState>) =>
    void run(async () => setState(await unwrap(action())));
  return { state, change, busy, error, loadError, retry };
}
