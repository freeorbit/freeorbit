import type { ReactNode } from "react";

import { Icon } from "../../content/Icon/Icon.tsx";
import { Button } from "../../controls/Button/Button.tsx";
import styles from "./HelpStrip.module.css";

export interface HelpStripProps {
  /** The bold line, such as "About the checklist". */
  title?: string;
  /** The explanation for this step. */
  children: ReactNode;
  hidden: boolean;
  onHide: () => void;
  onShow: () => void;
}

/** A short explanation at the top of a step, as a Breeze inline message. Hide is remembered by the app. */
export function HelpStrip({ title = "About this step", children, hidden, onHide, onShow }: HelpStripProps) {
  if (hidden) {
    return (
      <Button variant="text" size="small" className={styles.show} onClick={onShow}>
        About this step
      </Button>
    );
  }
  return (
    <aside className={styles.strip}>
      <span className={styles.icon}>
        <Icon name="info" size="medium" />
      </span>
      <div className={styles.copy}>
        <div className={styles.title}>{title}</div>
        <p className={styles.body}>{children}</p>
      </div>
      <Button variant="text" size="small" className={styles.hide} onClick={onHide}>
        Hide
      </Button>
    </aside>
  );
}
