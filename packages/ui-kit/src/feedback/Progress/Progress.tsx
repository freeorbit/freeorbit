import styles from "./Progress.module.css";

/** A fill's color: a status, the accent, or the done color's lighter steps for a share of done, such as the checklist's. */
export type ProgressTone = "done" | "done-mid" | "done-light" | "progress" | "accent" | "muted";

export interface ProgressSegment {
  value: number;
  tone: ProgressTone;
}

/**
 * How far something has run, the frames' `.progress` (MOD-099): a framed bar
 * filled in a status color. `segments` stack several fills, such as the
 * checklist's done, unsubscribed, and skipped. A bar with its words beside
 * it, such as the status bar's percent, is `decorative` and not read out.
 */
export function Progress({
  label,
  value = 0,
  max = 1,
  tone = "progress",
  segments,
  busy = false,
  decorative = false,
  className,
}: {
  label: string;
  value?: number;
  max?: number;
  tone?: ProgressTone;
  segments?: ProgressSegment[];
  /** How far is not known: one fill moves along the bar, and no value is read out. */
  busy?: boolean;
  decorative?: boolean;
  className?: string;
}) {
  const share = (part: number) => (max > 0 ? `${Math.max(0, Math.min(100, (part / max) * 100))}%` : "0%");
  const fills = segments ?? [{ value, tone }];
  const reading = decorative
    ? { "aria-hidden": true }
    : segments
      ? { role: "img", "aria-label": label }
      : busy
        ? { role: "progressbar", "aria-label": label }
        : { role: "progressbar", "aria-label": label, "aria-valuemin": 0, "aria-valuemax": max, "aria-valuenow": value };
  return (
    <div className={[styles.bar, className].filter(Boolean).join(" ")} {...reading}>
      {busy && <span className={`${styles[tone]} ${styles.moving}`} />}
      {!busy && fills.map((fill, n) => (
        <span key={n} className={styles[fill.tone]} style={{ width: share(fill.value) }} />
      ))}
    </div>
  );
}
