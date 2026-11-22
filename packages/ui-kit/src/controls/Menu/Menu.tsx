import type { HTMLAttributes } from "react";

import styles from "./Menu.module.css";

/**
 * The raised box that opens under a control (D-DS-070). Its parent is the
 * control's own box, which places it. The control gives it its role and what
 * it holds; the app has no right-click menus.
 */
export function Menu({ className, ...rest }: HTMLAttributes<HTMLDivElement>) {
  return <div className={className ? `${styles.menu} ${className}` : styles.menu} {...rest} />;
}
