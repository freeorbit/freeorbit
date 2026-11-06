import { useState } from "react";

import { Icon } from "./Icon.tsx";
import styles from "./GuideTabs.module.css";

export interface GuideTabItem {
  id: string;
  label: string;
  /** Marked suggested beside its name. At most one tab should be. */
  suggested?: boolean;
}

export interface GuideTabsProps {
  tabs: GuideTabItem[];
  active: string;
  onSelect: (id: string) => void;
  /** Given when the user may add a task of their own. A blank name is the plugin's to refuse. */
  onAdd?: (name: string) => void;
  busy?: boolean;
}

/**
 * A guide's task tabs (APP-24): each tab is a guide of its own, which the
 * plugin draws below. "Add a task" opens a name field in the row.
 */
export function GuideTabs({ tabs, active, onSelect, onAdd, busy = false }: GuideTabsProps) {
  const [adding, setAdding] = useState(false);
  const [name, setName] = useState("");

  function add() {
    onAdd?.(name);
    setName("");
    setAdding(false);
  }

  return (
    <div className={styles.row}>
      <div className={styles.tabs} role="tablist" aria-label="Tasks">
        {tabs.map((tab) => (
          <button
            key={tab.id}
            type="button"
            role="tab"
            aria-selected={tab.id === active}
            className={tab.id === active ? `${styles.tab} ${styles.active}` : styles.tab}
            onClick={() => onSelect(tab.id)}
          >
            {tab.label}
            {tab.suggested && <span className={styles.suggested}>Suggested</span>}
          </button>
        ))}
      </div>
      {onAdd &&
        (adding ? (
          <form
            className={styles.addForm}
            onSubmit={(event) => {
              event.preventDefault();
              add();
            }}
          >
            <input
              className={styles.field}
              aria-label="Task name"
              placeholder="Task name"
              value={name}
              autoFocus
              onChange={(event) => setName(event.target.value)}
            />
            <button type="submit" className={styles.add} disabled={busy}>
              Add
            </button>
            <button type="button" className={styles.add} onClick={() => setAdding(false)}>
              Cancel
            </button>
          </form>
        ) : (
          <button type="button" className={styles.add} disabled={busy} onClick={() => setAdding(true)}>
            <Icon name="add" size="small" />
            Add a task
          </button>
        ))}
    </div>
  );
}
