import type { ReactNode } from "react";

import { Icon, type IconName } from "../../content/Icon/Icon.tsx";
import styles from "./GroupBox.module.css";

/**
 * A Breeze group box: a frame with its title, an icon, and an optional tag
 * or status set into the top edge.
 */
export function GroupBox({
  title,
  icon,
  tag,
  children,
}: {
  title: string;
  icon?: IconName;
  /** Beside the title on the frame line, such as a Pill. */
  tag?: ReactNode;
  children: ReactNode;
}) {
  return (
    <section className={styles.box}>
      <div className={styles.legend}>
        <h2 className={styles.title}>
          {icon && <Icon name={icon} size="medium" />}
          {title}
        </h2>
        {tag && <span className={styles.tag}>{tag}</span>}
      </div>
      {children}
    </section>
  );
}
