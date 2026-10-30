import type { ReactNode } from "react";

import { Icon, type IconName } from "./Icon.tsx";
import styles from "./GroupBox.module.css";

/** A Breeze group box: a frame with its title, and an icon, set into the top edge. */
export function GroupBox({ title, icon, children }: { title: string; icon?: IconName; children: ReactNode }) {
  return (
    <section className={styles.box}>
      <h2 className={styles.title}>
        {icon && <Icon name={icon} size="medium" />}
        {title}
      </h2>
      {children}
    </section>
  );
}
