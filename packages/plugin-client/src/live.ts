import { listen } from "@tauri-apps/api/event";
import { useEffect, useRef } from "react";

import { touches, type Changed, type Watch } from "./changes";

/** What a page does with each read, and with a failed one. */
export interface PollHandlers<T> {
  onData: (data: T) => void;
  onError?: (err: unknown) => void;
}

/**
 * The event a batch of changed data arrives as (D-APP-081). The desktop app
 * sends it under the same name; `tools/check/data-changed.test.mjs` holds the two together.
 */
export const DATA_CHANGED = "data-changed";

/** How often a page re-reads anyway, in case an event was missed. */
const FALLBACK_MS = 30_000;

/** The least time between two reads, so a job's writes cost at most two a second (PERF-023). */
const GAP_MS = 500;

/**
 * Run `command` now, then again whenever data it `watches` changes, and every
 * 30 s as a fallback, until the component unmounts or `on` turns false. Reads
 * are at least 500 ms apart: changes in between make one more read when the
 * gap ends, so the page shows the last state and a busy job cannot set the
 * pace (D-APP-080, PERF-023). The latest `command` and handlers are used on
 * each run, so callers can pass inline functions.
 */
export function useLive<T>(
  command: () => Promise<T>,
  watches: Watch | Watch[],
  handlers: PollHandlers<T>,
  on = true,
): void {
  const latest = useRef({ command, handlers, watches: [watches].flat() });
  latest.current = { command, handlers, watches: [watches].flat() };

  useEffect(() => {
    if (!on) return;
    let gone = false;
    let running = false;
    let again = false;
    let timer = 0;
    let lastStart = 0;
    let trailing = 0;
    // Ask for a read: now, or when the gap since the last one ends.
    function ask() {
      if (running) {
        again = true;
        return;
      }
      if (trailing) return;
      const wait = lastStart + GAP_MS - Date.now();
      if (wait <= 0) {
        void run();
        return;
      }
      trailing = window.setTimeout(() => {
        trailing = 0;
        void run();
      }, wait);
    }
    async function run() {
      running = true;
      lastStart = Date.now();
      window.clearTimeout(timer);
      try {
        const data = await latest.current.command();
        if (!gone) latest.current.handlers.onData(data);
      } catch (err) {
        if (!gone) latest.current.handlers.onError?.(err);
      }
      running = false;
      if (gone) return;
      if (again) {
        again = false;
        ask();
        return;
      }
      timer = window.setTimeout(ask, FALLBACK_MS);
    }
    const stop = listen<Changed[]>(DATA_CHANGED, (event) => {
      if (touches(event.payload, latest.current.watches)) ask();
    });
    void run();
    return () => {
      gone = true;
      window.clearTimeout(timer);
      window.clearTimeout(trailing);
      void stop.then((unlisten) => unlisten());
    };
  }, [on]);
}
