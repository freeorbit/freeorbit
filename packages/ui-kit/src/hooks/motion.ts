import { useEffect, useRef, useState } from "react";
import { flushSync } from "react-dom";

const REDUCE = "(prefers-reduced-motion: reduce)";

/** Whether the system asks for less motion, kept current as it changes. The
 *  shell reads it while Reduce motion follows the system (APP-26.14). */
export function useSystemReducedMotion(): boolean {
  const [reduced, setReduced] = useState(() => typeof matchMedia === "function" && matchMedia(REDUCE).matches);
  useEffect(() => {
    if (typeof matchMedia !== "function") return;
    const query = matchMedia(REDUCE);
    const update = () => setReduced(query.matches);
    query.addEventListener("change", update);
    return () => query.removeEventListener("change", update);
  }, []);
  return reduced;
}

/** Whether a value just turned on: false at the last render and true now.
 *  False on the first render, so what opens already done stays still (D-DS-170). */
export function turnedOn(previous: boolean | undefined, value: boolean): boolean {
  return previous === false && value;
}

/** True for `forMs` after `value` turns from false to true while mounted. */
export function useTurnedOn(value: boolean, forMs: number): boolean {
  const previous = useRef<boolean | undefined>(undefined);
  const [on, setOn] = useState(false);
  useEffect(() => {
    const turned = turnedOn(previous.current, value);
    previous.current = value;
    if (!turned) return;
    setOn(true);
    const timer = setTimeout(() => setOn(false), forMs);
    return () => clearTimeout(timer);
  }, [value, forMs]);
  return on;
}

/** Runs `update` as a crossfade of the window (D-DS-168): a tab's content, or a
 *  row that leaves a list. Where the webview has no view transitions, or
 *  motion is reduced, the change is simply made. */
export function crossfade(update: () => void): void {
  const doc = document as Document & { startViewTransition?: (callback: () => void) => unknown };
  if (typeof doc.startViewTransition !== "function" || document.documentElement.dataset.motion === "reduce") {
    update();
    return;
  }
  doc.startViewTransition(() => flushSync(update));
}
