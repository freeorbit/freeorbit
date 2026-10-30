import { useState } from "react";

import { errorText } from "./format";

/**
 * One action at a time, with its error kept for the page to show. `run` clears
 * the old error, marks the page busy, and resolves to whether the action worked.
 */
export function useAction() {
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  async function run(action: () => Promise<unknown>): Promise<boolean> {
    setBusy(true);
    setError(null);
    try {
      await action();
      return true;
    } catch (err) {
      setError(errorText(err));
      return false;
    } finally {
      setBusy(false);
    }
  }

  return { busy, error, setError, run };
}
