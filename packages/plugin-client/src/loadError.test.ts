import assert from "node:assert/strict";
import { test } from "node:test";

import { withLoadError } from "./loadError.ts";

// ERR-086: a read's error and an action's error are two slots. Before, pages
// passed the action's setError to useLive, so a good read wiped a failed
// Export's message, and on most pages a failed read's line never left.
test("a failed read sets the load error, and the next good read clears it", () => {
  let loadError: string | null = null;
  const seen: number[] = [];
  const handlers = withLoadError<number>((n) => seen.push(n), (text) => (loadError = text));

  handlers.onError?.(new Error("Could not read the move."));
  assert.equal(loadError, "Could not read the move.");

  handlers.onData(1);
  assert.equal(loadError, null);
  assert.deepEqual(seen, [1]);
});
