import { useCallback, useEffect, useState } from "react";

import type { Watch } from "./changes";
import { errorText } from "./format";
import { useLive } from "./live";

/**
 * A plugin overview's data: start the journey once, then read `load` live on
 * `watches`. `retry` runs a failed first read again from where it stopped:
 * the start when it failed, else the read (UI-043). Both overviews use it
 * (MOD-375).
 */
export function useJourneyLive<T>(
  start: () => Promise<unknown>,
  load: () => Promise<T>,
  watches: Watch | Watch[],
): { view: T | null; error: string | null; retry: () => void } {
  const [view, setView] = useState<T | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [journeyOpen, setJourneyOpen] = useState(false);

  const openJourney = useCallback(() => {
    void start()
      .then(() => setJourneyOpen(true))
      .catch((err) => setError(errorText(err)));
    // The start is the plugin's own command, the same on every render.
  }, []);
  useEffect(openJourney, [openJourney]);

  const reload = useLive(
    load,
    watches,
    {
      onData: (next) => {
        setError(null);
        setView(next);
      },
      onError: (err) => setError(errorText(err)),
    },
    journeyOpen,
  );
  return { view, error, retry: journeyOpen ? reload : openJourney };
}
