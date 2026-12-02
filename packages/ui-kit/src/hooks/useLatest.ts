import { useCallback, useLayoutEffect, useRef } from "react";

/**
 * A ref that always holds the latest `value`, set after each render, never
 * during it, so a callback made once can read what the page has now (MOD-311).
 */
export function useLatest<T>(value: T): { readonly current: T } {
  const latest = useRef(value);
  useLayoutEffect(() => {
    latest.current = value;
  });
  return latest;
}

/** A function that keeps its identity while always calling the latest one given, for memoized rows (PERF-011). */
export function useStableCallback<A extends unknown[], R>(fn: (...args: A) => R): (...args: A) => R {
  const latest = useLatest(fn);
  return useCallback((...args: A) => latest.current(...args), [latest]);
}
