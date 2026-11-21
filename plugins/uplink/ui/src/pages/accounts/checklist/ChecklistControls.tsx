import { Button, Panel, Progress as ProgressBar, type ProgressTone, Select, Status } from "@freeorbit/ui-kit";
import type { CategoryOption, FoundService } from "@freeorbit/plugin-client";
import type { ReactNode } from "react";

import styles from "./ChecklistControls.module.css";

/** Count order on `gm-accounts`: done first, to do last and largest. */
export const STATUS_COUNTS: { id: FoundService["status"]; label: string; segment?: string }[] = [
  { id: "done", label: "Done", segment: "done" },
  { id: "unsubscribe", label: "Unsubscribe", segment: "unsubscribe" },
  { id: "delete-account", label: "Delete account", segment: "delete" },
  { id: "skipped", label: "Skipped", segment: "skipped" },
  { id: "todo", label: "To do" },
];

/** Each status's share of the bar, as the frames' done steps (MOD-099). */
const SEGMENT_TONE: Record<string, ProgressTone> = { done: "done", unsubscribe: "done-mid", delete: "done-light", skipped: "muted" };

/** The bar and counts above the checklist. The active status filter's count is bold; Done keeps its icon in place of bold.
 * A note, such as how many services have no guide, takes the box's last row (gm-accounts-found). */
export function Progress({ rows, active, note }: { rows: FoundService[]; active: string; note?: ReactNode }) {
  const total = rows.length;
  const counts = new Map<string, number>();
  for (const row of rows) counts.set(row.status, (counts.get(row.status) ?? 0) + 1);
  const summary = STATUS_COUNTS.map((status) => `${status.label} ${counts.get(status.id) ?? 0}`).join(", ");
  return (
    <Panel inner className={styles.progress}>
      <ProgressBar
        className={styles.bar}
        label={summary}
        max={total}
        segments={STATUS_COUNTS.filter((status) => status.segment).map((status) => ({
          value: counts.get(status.id) ?? 0,
          tone: SEGMENT_TONE[status.segment ?? ""] ?? "muted",
        }))}
      />
      <div className={styles.counts}>
        {STATUS_COUNTS.map((status) => {
          const text = `${status.label} ${counts.get(status.id) ?? 0}`;
          // Done carries its icon, as the checklist frame draws it.
          if (status.id === "done") return <Status key={status.id} state="done">{text}</Status>;
          return status.id === active ? (
            <strong key={status.id}>{text}</strong>
          ) : (
            <span key={status.id}>{text}</span>
          );
        })}
      </div>
      {note && <div className={styles.note}>{note}</div>}
    </Panel>
  );
}

/** A filter for the checklist, as a small menu (CS-SHARE). */
export function FilterMenu({
  label,
  value,
  options,
  onChange,
}: {
  label: string;
  value: string;
  options: { id: string; label: string }[];
  onChange: (id: string) => void;
}) {
  return (
    <Select
      look="small"
      label={label}
      value={value}
      options={options.map((option) => ({ value: option.id, label: option.label }))}
      onChange={onChange}
    />
  );
}

/** Up and down buttons that move a service or a group in reorder mode. */
export function Arrows({
  what,
  busy,
  canEarlier,
  canLater,
  onMove,
}: {
  what: string;
  busy: boolean;
  canEarlier: boolean;
  canLater: boolean;
  onMove: (direction: "earlier" | "later") => void;
}) {
  return (
    <span className={styles.arrows}>
      <Button size="square" aria-label={`Move ${what} earlier`} disabled={busy || !canEarlier} onClick={() => onMove("earlier")}>
        ↑
      </Button>
      <Button size="square" aria-label={`Move ${what} later`} disabled={busy || !canLater} onClick={() => onMove("later")}>
        ↓
      </Button>
    </span>
  );
}

/** "Change category" on the open service, a menu of every category. */
export function CategoryMenu({
  current,
  categories,
  busy,
  onPick,
}: {
  current: string;
  categories: CategoryOption[];
  busy: boolean;
  onPick: (categoryId: string) => void;
}) {
  return (
    <Select
      look="text"
      label="Change category"
      shows="Change category"
      value={current}
      disabled={busy}
      options={categories.map((category) => ({ value: category.id, label: category.label }))}
      onChange={onPick}
    />
  );
}
