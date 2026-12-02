import type { ReactNode } from "react";

import styles from "./SectionLabel.module.css";

/**
 * The small uppercase label above a group, such as "Plugins" or "Built in".
 * `as` names its element, as a `span` in a head row or a `dt` in a list of
 * facts. `flush` drops its space below, for a label in a row or one a page
 * places itself: a page sets `--section-label-margin` on its own class
 * (MOD-322).
 */
export function SectionLabel({
  children,
  as: Tag = "div",
  flush = false,
  className,
}: {
  children: ReactNode;
  as?: "div" | "span" | "dt";
  flush?: boolean;
  className?: string;
}) {
  const classes = [styles.label, flush ? styles.flush : "", className ?? ""].filter(Boolean).join(" ");
  return <Tag className={classes}>{children}</Tag>;
}
