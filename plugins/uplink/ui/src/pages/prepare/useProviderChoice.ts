import { useEffect, useState } from "react";

import {
  commands,
  errorText,
  unwrap,
  type ProviderChoice,
  type Setup as SetupState,
} from "@freeorbit/plugin-client";

/** The provider list, the row selected in it, and the new account's setup, read once when Prepare opens.
 *  A failed read keeps its own error, for the pane's Try again (UI-033, D-DS-191). */
export function useProviderChoice(run: (action: () => Promise<unknown>) => Promise<boolean>) {
  const [choice, setChoice] = useState<ProviderChoice | null>(null);
  const [setup, setSetup] = useState<SetupState | null>(null);
  const [loaded, setLoaded] = useState(false);
  const [selected, setSelected] = useState<string | null>(null);
  const [loadError, setLoadError] = useState<string | null>(null);
  const [attempt, setAttempt] = useState(0);

  useEffect(() => {
    let gone = false;
    setLoadError(null);
    void (async () => {
      try {
        await unwrap(commands.uplinkStartJourney());
        const next = await unwrap(commands.uplinkProviderChoice());
        const nextSetup = await unwrap(commands.uplinkSetup());
        if (gone) return;
        setChoice(next);
        setSelected(next.pickedId ?? null);
        setSetup(nextSetup);
        setLoaded(true);
      } catch (err) {
        if (!gone) setLoadError(errorText(err));
      }
    })();
    return () => {
      gone = true;
    };
  }, [attempt]);

  const retry = () => setAttempt((n) => n + 1);

  // Keeps the selected provider, then reads the setup it leads to.
  async function confirmPick() {
    if (!selected) return;
    await run(async () => {
      const next = await unwrap(commands.uplinkPickProvider(selected));
      setChoice(next);
      setSelected(next.pickedId ?? null);
      setSetup(await unwrap(commands.uplinkSetup()));
    });
  }

  return { choice, setup, setSetup, loaded, providersError: loadError, retryProviders: retry, selected, setSelected, confirmPick };
}
