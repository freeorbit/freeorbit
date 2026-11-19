import { useEffect, useState } from "react";

import {
  commands,
  errorText,
  unwrap,
  type ProviderChoice,
  type Setup as SetupState,
} from "@freeorbit/plugin-client";

/** The provider list, the row selected in it, and the new account's setup, read once when Prepare opens. */
export function useProviderChoice(
  setError: (error: string | null) => void,
  run: (action: () => Promise<unknown>) => Promise<boolean>,
) {
  const [choice, setChoice] = useState<ProviderChoice | null>(null);
  const [setup, setSetup] = useState<SetupState | null>(null);
  const [loaded, setLoaded] = useState(false);
  const [selected, setSelected] = useState<string | null>(null);

  useEffect(() => {
    let gone = false;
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
        if (!gone) setError(errorText(err));
      }
    })();
    return () => {
      gone = true;
    };
  }, []);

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

  return { choice, setup, setSetup, loaded, selected, setSelected, confirmPick };
}
