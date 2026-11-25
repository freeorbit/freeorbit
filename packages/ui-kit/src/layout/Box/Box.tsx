import type { HTMLAttributes, ReactNode } from "react";

import styles from "./Box.module.css";

type DivProps = HTMLAttributes<HTMLDivElement>;

function join(...names: (string | false | undefined)[]) {
  return names.filter(Boolean).join(" ");
}

/**
 * A framed box, the frames' `.panel`. `tight` is `.panel.tight`, and `inner`
 * is the frames' `.box`: a frame set inside a panel, with no shadow.
 */
export function Panel({ tight, inner, className, ...rest }: DivProps & { tight?: boolean; inner?: boolean }) {
  return <div className={join(styles.panel, tight && styles.tight, inner && styles.inner, className)} {...rest} />;
}

/**
 * A grey well with no frame, the frames' `.inset`, for a note or a short list
 * set into a panel, such as what is kept and what is not. `quiet` is the darker
 * well of an "after this step" note.
 */
export function Inset({ quiet, className, ...rest }: DivProps & { quiet?: boolean }) {
  return <div className={join(styles.inset, quiet && styles.quiet, className)} {...rest} />;
}

/**
 * A framed list of rows with lines between them, the frames' `.rows`. Each
 * child is a `Row`, or any element that is one row. `plain` drops the fill.
 */
export function Rows({ plain, className, ...rest }: DivProps & { plain?: boolean }) {
  return <div className={join(rowsClass(plain), className)} {...rest} />;
}

/** The framed rows' drawing, for a list that is not a `div`, such as InfoList's `ul` (D-DS-095). */
export function rowsClass(plain?: boolean): string {
  return join(styles.rows, plain && styles.plain);
}

/**
 * A tinted strip at the top of a `Rows` frame (D-DS-146), such as Tick all, a
 * count, or a list's own words. Its first child is the frame's first row, so
 * the frame's line falls under it. A child marked `rowsEnd` sits at the end.
 */
export function RowsHead({ className, ...rest }: DivProps) {
  return <div className={join(styles.strip, styles.head, className)} {...rest} />;
}

/** A muted strip at the bottom of a `Rows` frame (D-DS-146), such as a total or a note. */
export function RowsFoot({ className, ...rest }: DivProps) {
  return <div className={join(styles.strip, styles.foot, className)} {...rest} />;
}

/** The class that puts a strip's child at its end. */
export const rowsEnd = styles.end;

/**
 * One row of `Rows`, the frames' `.row`: its main part grows, and `trail`
 * sits at the end, such as a status or a button.
 */
export function Row({
  trail,
  compact,
  open,
  className,
  children,
  ...rest
}: DivProps & { trail?: ReactNode; compact?: boolean; open?: boolean }) {
  return (
    <div className={join(styles.row, compact && styles.compact, open && styles.open, className)} {...rest}>
      <div className={styles.grow}>{children}</div>
      {trail !== undefined && <div className={styles.trail}>{trail}</div>}
    </div>
  );
}
