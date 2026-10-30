import { useEffect, useRef } from "react";

export interface PollHandlers<T> {
  onData: (data: T) => void;
  onError?: (err: unknown) => void;
}

/**
 * Run `command` now, then again `ms` after each run ends, until the component
 * unmounts or `on` turns false. Turning `on` back to true starts again at once.
 * `ms` can depend on the last result, which is null after a failure. The latest
 * `command` and handlers are used on each run, so callers can pass inline functions.
 */
export function usePolled<T>(
  command: () => Promise<T>,
  ms: number | ((last: T | null) => number),
  handlers: PollHandlers<T>,
  on = true,
): void {
  const latest = useRef({ command, ms, handlers });
  latest.current = { command, ms, handlers };

  useEffect(() => {
    if (!on) return;
    let gone = false;
    let timer = 0;
    async function tick() {
      let last: T | null = null;
      try {
        last = await latest.current.command();
        if (!gone) latest.current.handlers.onData(last);
      } catch (err) {
        if (!gone) latest.current.handlers.onError?.(err);
      }
      if (gone) return;
      const { ms: wait } = latest.current;
      timer = window.setTimeout(() => void tick(), typeof wait === "number" ? wait : wait(last));
    }
    void tick();
    return () => {
      gone = true;
      window.clearTimeout(timer);
    };
  }, [on]);
}
