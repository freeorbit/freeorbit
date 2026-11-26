import { useState, type ReactNode } from "react";

import { Button } from "../../controls/Button/Button.tsx";
import { TextField } from "../../controls/Field/Field.tsx";
import { Icon } from "../Icon/Icon.tsx";
import { SuggestedMark } from "../SuggestedMark/SuggestedMark.tsx";
import { Tooltip } from "../Tooltip/Tooltip.tsx";
import styles from "./GuideTabs.module.css";

export interface GuideTabItem {
  id: string;
  label: string;
  /** Marked with Suggested's lightbulb beside its name, the word in its tooltip (D-DS-159). At most one tab should be. */
  suggested?: boolean;
}

export interface GuideTabsProps {
  tabs: GuideTabItem[];
  active: string;
  onSelect: (id: string) => void;
  /** Given when the user may add a task of their own. A blank name is the plugin's to refuse. */
  onAdd?: (name: string) => void;
  busy?: boolean;
  /** The open tab's guide. Given, the tabs and the guide are one bordered box, and the guide scrolls under the tabs above the breakpoint. */
  children?: ReactNode;
}

/**
 * A guide's task tabs (APP-24): each tab is a guide of its own, which the
 * plugin draws below. "Add a task" opens a name field in the row.
 */
export function GuideTabs({ tabs, active, onSelect, onAdd, busy = false, children }: GuideTabsProps) {
  const [adding, setAdding] = useState(false);
  const [name, setName] = useState("");

  function add() {
    onAdd?.(name);
    setName("");
    setAdding(false);
  }

  const row = (
    <div className={styles.row}>
      <div className={styles.tabs} role="tablist" aria-label="Tasks">
        {tabs.map((tab) => (
          <Tooltip key={tab.id} text={tab.suggested ? "Suggested" : null}>
            <button
              type="button"
              role="tab"
              aria-selected={tab.id === active}
              className={tab.id === active ? `${styles.tab} ${styles.active}` : styles.tab}
              onClick={() => onSelect(tab.id)}
            >
              {tab.label}
              {tab.suggested && (
                <span className={styles.suggested}>
                  <SuggestedMark />
                </span>
              )}
            </button>
          </Tooltip>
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
            <TextField
              size="small"
              className={styles.field}
              aria-label="Task name"
              placeholder="Task name"
              value={name}
              autoFocus
              onChange={(event) => setName(event.target.value)}
            />
            <Button type="submit" variant="text" size="small" className={styles.add} busy={busy}>
              Add
            </Button>
            <Button variant="text" size="small" className={styles.add} onClick={() => setAdding(false)}>
              Cancel
            </Button>
          </form>
        ) : (
          <Button variant="text" size="small" className={styles.add} busy={busy} onClick={() => setAdding(true)}>
            <Icon name="add" size="small" />
            Add a task
          </Button>
        ))}
    </div>
  );
  if (children === undefined) return row;
  return (
    <div className={styles.box}>
      {row}
      <div className={styles.body} role="tabpanel">
        {children}
      </div>
    </div>
  );
}
