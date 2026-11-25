import type { HTMLAttributes, ReactNode } from "react";

import styles from "./Table.module.css";

/**
 * Rows under column heads (D-DS-071, D-DS-141): in its own frame, with a
 * tinted head, as the Rows frame draws a list. Its children are the table's
 * own `thead` and `tbody`. The first column names the row, in strong text;
 * with a `TableTick` column first, the column after it does. `named={false}`
 * is a table whose cells set their own weight. `fixed` keeps the columns at
 * the widths the page sets on its cells or `col`s, so a long name keeps its
 * ellipsis. A page sets the room around the table with `className`. `small`
 * is small text, for a narrow place. `tabIndex={0}` lets the arrow keys
 * scroll a wide one.
 */
export function Table({
  small = false,
  fixed = false,
  named = true,
  className,
  children,
  ...rest
}: { small?: boolean; fixed?: boolean; named?: boolean; children: ReactNode } & HTMLAttributes<HTMLDivElement>) {
  const classes = [styles.table, named && styles.named, fixed && styles.fixed, small && styles.small].filter(Boolean).join(" ");
  return (
    <div className={className ? `${styles.wrap} ${className}` : styles.wrap} {...rest}>
      <table className={classes}>{children}</table>
    </div>
  );
}

/**
 * The narrow first column of a table whose rows are ticked: the row's
 * checkbox, or in the head, nothing or a tick for every row.
 */
export function TableTick({ head = false, children }: { head?: boolean; children?: ReactNode }) {
  return head ? <th className={styles.tick}>{children}</th> : <td className={styles.tick}>{children}</td>;
}

/** One row of a table. `muted` is a row with nothing to show yet, or one left out. */
export function TableRow({ muted = false, className, ...rest }: { muted?: boolean } & HTMLAttributes<HTMLTableRowElement>) {
  const classes = [muted && styles.muted, className].filter(Boolean).join(" ");
  return <tr className={classes || undefined} {...rest} />;
}

/**
 * The room the rows scrolled away take, for a long table that builds only
 * the rows in view (`useRowWindow`, D-DS-138). It draws nothing, and the row
 * after it keeps its line.
 */
export function TableGap({ height, columns }: { height: number; columns: number }) {
  if (height <= 0) return null;
  return (
    <tr aria-hidden="true" className={styles.gap}>
      <td colSpan={columns} style={{ height }} />
    </tr>
  );
}
