import { listen } from "@tauri-apps/api/event";
import { useCallback, useEffect, useRef, useState } from "react";

import { gapFor, touches, type Changed, type Watch } from "./changes";
import { useLatest } from "./latest";
import { withLoadError, type PollHandlers } from "./loadError";
import { pace } from "./pace";

export type { PollHandlers };

/**
 * The event a batch of changed data arrives as (D-APP-081). The desktop app
 * sends it under the same name; `tools/check/data-changed.test.mjs` holds the two together.
 */
export const DATA_CHANGED = "data-changed";

/** How often a page re-reads anyway, in case an event was missed. */
const FALLBACK_MS = 30_000;

/**
 * Run `command` now, then again whenever data it `watches` changes, and every
 * 30 s as a fallback, until the component unmounts or `on` turns false. Reads
 * are at least 500 ms apart, or 50 ms for a chat alone, from the watches when
 * it starts: changes in between make one more read when the gap ends, so the
 * page shows the last state and a busy job cannot set the pace (D-APP-080,
 * PERF-023, PERF-029). The latest `command` and handlers are used on
 * each run, so callers can pass inline functions.
 *
 * Returns `reload`, which asks for the same read again, paced as any other,
 * for a failed load's Try again (MOD-298).
 */
export function useLive<T>(
  command: () => Promise<T>,
  watches: Watch | Watch[],
  handlers: PollHandlers<T>,
  on = true,
): () => void {
  const wanted = useRef<(() => void) | null>(null);
  // Set after each render, never during it (MOD-311).
  const latest = useLatest({ command, handlers, watches: [watches].flat() });

  useEffect(() => {
    if (!on) return;
    let gone = false;
    const reads = pace(
      async () => {
        try {
          const data = await latest.current.command();
          if (!gone) latest.current.handlers.onData(data);
        } catch (err) {
          if (!gone) latest.current.handlers.onError?.(err);
        }
      },
      gapFor(latest.current.watches),
      FALLBACK_MS,
    );
    wanted.current = reads.want;
    const stop = listen<Changed[]>(DATA_CHANGED, (event) => {
      if (touches(event.payload, latest.current.watches)) reads.want();
    });
    return () => {
      gone = true;
      reads.stop();
      wanted.current = null;
      void stop.then((unlisten) => unlisten());
    };
  }, [on]);

  return useCallback(() => wanted.current?.(), []);
}

/**
 * `useLive` for a page that also runs actions: the read's error is kept in
 * `loadError`, apart from the action's, so a read never hides a failed
 * action's message and a recovered page drops its red line (ERR-086).
 * `retry` clears it and reads again, for a failed load's Try again.
 */
export function useLiveLoad<T>(
  command: () => Promise<T>,
  watches: Watch | Watch[],
  onData: (data: T) => void,
  on = true,
): { loadError: string | null; retry: () => void } {
  const [loadError, setLoadError] = useState<string | null>(null);
  const reload = useLive(command, watches, withLoadError(onData, setLoadError), on);
  const retry = useCallback(() => {
    setLoadError(null);
    reload();
  }, [reload]);
  return { loadError, retry };
}
