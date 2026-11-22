import type { ReactNode } from "react";

import { Icon, type IconName } from "../../content/Icon/Icon.tsx";
import styles from "./GroupBox.module.css";

/**
 * A Breeze group box: a frame with its title, an icon, and an optional tag
 * or status set into the top edge. `end` sits at the far end of that edge,
 * and `accent` draws the frame in the accent color, as the suggested part of
 * an overview does.
 */
export function GroupBox({
  title,
  icon,
  tag,
  end,
  accent = false,
  className,
  children,
}: {
  title: string;
  icon?: IconName;
  /** Beside the title on the frame line, such as a Pill. */
  tag?: ReactNode;
  /** At the far end of the frame line, such as "Suggested next". */
  end?: ReactNode;
  accent?: boolean;
  /** The layout of what the box holds. */
  className?: string;
  children: ReactNode;
}) {
  return (
    <section className={[styles.box, accent && styles.accent, className].filter(Boolean).join(" ")}>
      <div className={styles.legend}>
        <h2 className={styles.title}>
          {icon && <Icon name={icon} size="medium" />}
          {title}
        </h2>
        {tag && <span className={styles.tag}>{tag}</span>}
        {end && <span className={styles.end}>{end}</span>}
      </div>
      {children}
    </section>
  );
}
