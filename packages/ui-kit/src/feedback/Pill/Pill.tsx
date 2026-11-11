import type { ReactNode } from "react";

import { Status, type StatusState } from "../Status/Status.tsx";
import styles from "./Pill.module.css";

/** A tag, or a status. A status tone draws its icon and color, with no frame. */
export type PillTone = "neutral" | "accent" | "danger" | StatusState;

const TAGS = new Set<PillTone>(["neutral", "accent", "danger"]);

export function Pill({ tone = "neutral", children }: { tone?: PillTone; children: ReactNode }) {
  if (!TAGS.has(tone)) return <Status state={tone as StatusState}>{children}</Status>;
  return <span className={`${styles.pill} ${styles[tone]}`}>{children}</span>;
}
