import type { ReactNode } from "react";

import { crossfade } from "../../hooks/motion.ts";
import styles from "./PageTabs.module.css";

export interface PageTab<T extends string> {
  id: T;
  label: string;
  /** Beside the label, such as a status or a count. */
  note?: ReactNode;
}

/**
 * The tabs across the top of a page, the frames' `.tabs`, with actions such as
 * Export at the end of the row. Each tab shows a part of the page below.
 */
export function PageTabs<T extends string>({
  tabs,
  active,
  onSelect,
  actions,
  label = "Parts of this page",
}: {
  tabs: PageTab<T>[];
  active: T | null;
  onSelect: (id: T) => void;
  actions?: ReactNode;
  label?: string;
}) {
  return (
    <div className={styles.row}>
      <div className={styles.tabs} role="tablist" aria-label={label}>
        {tabs.map((tab) => (
          <button key={tab.id} type="button" role="tab" className={styles.tab} aria-selected={tab.id === active} onClick={() => crossfade(() => onSelect(tab.id))}>
            {tab.label}
            {tab.note && <span className={styles.note}>{tab.note}</span>}
          </button>
        ))}
      </div>
      {actions && <div className={styles.actions}>{actions}</div>}
    </div>
  );
}
