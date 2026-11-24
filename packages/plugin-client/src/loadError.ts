// A page's load error, kept apart from its actions' errors (ERR-086). Kept
// apart from `useLive` so it runs, and is tested, without the app.

import { errorText } from "./format.ts";

/** What a page does with each read, and with a failed one. */
export interface PollHandlers<T> {
  onData: (data: T) => void;
  onError?: (err: unknown) => void;
}

/**
 * Read handlers that keep the load error in its own slot: a failed read sets
 * it, and the next good read clears it. An action's error is never touched,
 * so a read cannot hide it, and a failed read cannot outlive a good one.
 */
export function withLoadError<T>(onData: (data: T) => void, setLoadError: (text: string | null) => void): PollHandlers<T> {
  return {
    onData: (data) => {
      setLoadError(null);
      onData(data);
    },
    onError: (err) => setLoadError(errorText(err)),
  };
}
