// How useLive paces its reads (D-APP-080, PERF-023). Kept apart from the
// hook so it runs, and is tested with fake timers, without the app.

/** A paced reader: `want` asks for a read, `stop` ends it. */
export interface Pace {
  want: () => void;
  stop: () => void;
}

/**
 * Read now, then on each `want` and every `fallbackMs` after the last read.
 * Reads never overlap and start at least `gapMs` apart: wants in between make
 * one more read when the gap ends, so the last state is always read.
 * `read` reports its own errors.
 */
export function pace(read: () => Promise<void>, gapMs: number, fallbackMs: number): Pace {
  let gone = false;
  let running = false;
  let again = false;
  let fallback: ReturnType<typeof setTimeout> | undefined;
  let trailing: ReturnType<typeof setTimeout> | undefined;
  let lastStart = 0;

  function want() {
    if (gone) return;
    if (running) {
      again = true;
      return;
    }
    if (trailing) return;
    const wait = lastStart + gapMs - Date.now();
    if (wait <= 0) {
      void run();
      return;
    }
    trailing = setTimeout(() => {
      trailing = undefined;
      void run();
    }, wait);
  }

  async function run() {
    running = true;
    lastStart = Date.now();
    clearTimeout(fallback);
    try {
      await read();
    } catch {
      // `read` reports its own errors; a throw still ends the read.
    }
    running = false;
    if (gone) return;
    if (again) {
      again = false;
      want();
      return;
    }
    fallback = setTimeout(want, fallbackMs);
  }

  void run();
  return {
    want,
    stop() {
      gone = true;
      clearTimeout(fallback);
      clearTimeout(trailing);
    },
  };
}
