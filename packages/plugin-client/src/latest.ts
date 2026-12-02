import { useLayoutEffect, useRef } from "react";

/**
 * A ref that always holds the latest `value`, set after each render, never
 * during it, for plugin-client's own hooks (MOD-311). The ui-kit has the same
 * for pages; plugin-client does not depend on the ui-kit.
 */
export function useLatest<T>(value: T): { readonly current: T } {
  const latest = useRef(value);
  useLayoutEffect(() => {
    latest.current = value;
  });
  return latest;
}
