import type { HTMLAttributes, ReactNode } from "react";

import styles from "./Table.module.css";

/**
 * Counts and comparisons in rows and columns (D-DS-071). Its children are the
 * table's own `thead` and `tbody`. The first column names the row. `framed`
 * gives it its own frame and tighter rows, for a short list of counts. A page
 * sets a column's width on its cells, and the room around the table with
 * `className`. `tabIndex={0}` lets the arrow keys scroll a wide one.
 */
export function Table({
  framed = false,
  className,
  children,
  ...rest
}: { framed?: boolean; children: ReactNode } & HTMLAttributes<HTMLDivElement>) {
  return (
    <div className={className ? `${styles.wrap} ${className}` : styles.wrap} {...rest}>
      <table className={framed ? `${styles.table} ${styles.framed}` : styles.table}>{children}</table>
    </div>
  );
}

/** One row of a table. `muted` is a row with nothing to show yet. */
export function TableRow({ muted = false, className, ...rest }: { muted?: boolean } & HTMLAttributes<HTMLTableRowElement>) {
  const classes = [muted && styles.muted, className].filter(Boolean).join(" ");
  return <tr className={classes || undefined} {...rest} />;
}
