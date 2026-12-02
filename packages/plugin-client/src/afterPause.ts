import { useEffect } from "react";

import { useLatest } from "./latest";

/**
 * Run `work` once `value` has stayed the same for `ms`, as typing pauses, not
 * on each key. `current()` says whether a later value has replaced this one
 * since, so a slow reply never lands on newer typing (MOD-395).
 */
export function useAfterPause<V>(value: V, ms: number, work: (value: V, current: () => boolean) => void): void {
  const latest = useLatest(work);
  useEffect(() => {
    let gone = false;
    const wait = setTimeout(() => latest.current(value, () => !gone), ms);
    return () => {
      gone = true;
      clearTimeout(wait);
    };
  }, [value, ms]);
}
