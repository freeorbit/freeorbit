import type { ReactNode } from "react";

import { Icon } from "../../content/Icon/Icon.tsx";
import { useTurnedOn } from "../../hooks/motion.ts";
import styles from "./Status.module.css";

/** Where something stands. Each state has its own icon and color (docs/design/design-system.md, "Color"). */
export type StatusState = "done" | "progress" | "waiting" | "failed" | "none" | "skipped";

/** How long a mark that just turned Done keeps its class: the draw, then still. */
const TURN_MS = 400;

/** A status as an icon and a word in the state's color. Color is never the only signal. */
export function Status({ state, children }: { state: StatusState; children: ReactNode }) {
  // A status turning Done while shown draws its mark in, once (D-DS-170).
  const turned = useTurnedOn(state === "done", TURN_MS);
  return (
    <span className={[styles.status, styles[state], turned && styles.turned].filter(Boolean).join(" ")}>
      <Icon name={state} size="small" />
      <span>{children}</span>
    </span>
  );
}
