import { useEffect, useRef, useState, type RefObject } from "react";

import { Icon } from "@dealphabet/ui-kit";
import type { CategoryOption, FoundService } from "@dealphabet/plugin-client";

import styles from "./ChecklistControls.module.css";

/** Count order on `gm-accounts`: done first, to do last and largest. */
export const STATUS_COUNTS: { id: FoundService["status"]; label: string; segment?: string }[] = [
  { id: "done", label: "Done", segment: "done" },
  { id: "unsubscribe", label: "Unsubscribe", segment: "unsubscribe" },
  { id: "delete-account", label: "Delete account", segment: "delete" },
  { id: "skipped", label: "Skipped", segment: "skipped" },
  { id: "todo", label: "To do" },
];

function segmentClass(segment: string): string {
  if (segment === "done") return styles.segDone ?? "";
  if (segment === "unsubscribe") return styles.segUnsubscribe ?? "";
  if (segment === "delete") return styles.segDelete ?? "";
  return styles.segSkipped ?? "";
}

/** The bar and counts above the checklist. The active status filter's count is bold. */
export function Progress({ rows, active }: { rows: FoundService[]; active: string }) {
  const total = rows.length;
  const counts = new Map<string, number>();
  for (const row of rows) counts.set(row.status, (counts.get(row.status) ?? 0) + 1);
  const summary = STATUS_COUNTS.map((status) => `${status.label} ${counts.get(status.id) ?? 0}`).join(", ");
  return (
    <div className={styles.progress}>
      <div className={styles.bar} role="img" aria-label={summary}>
        {STATUS_COUNTS.filter((status) => status.segment).map((status) => (
          <span
            key={status.id}
            className={segmentClass(status.segment ?? "")}
            style={{ width: total === 0 ? 0 : `${((counts.get(status.id) ?? 0) / total) * 100}%` }}
          />
        ))}
      </div>
      <div className={styles.counts}>
        {STATUS_COUNTS.map((status) => {
          const text = `${status.label} ${counts.get(status.id) ?? 0}`;
          return status.id === active ? (
            <strong key={status.id}>{text}</strong>
          ) : (
            <span key={status.id}>{text}</span>
          );
        })}
      </div>
    </div>
  );
}

/** Close an open menu on a click outside its box or on Escape. */
function useCloseOnAway(open: boolean, setOpen: (open: boolean) => void, box: RefObject<HTMLDivElement | null>) {
  useEffect(() => {
    if (!open) return;
    function away(event: MouseEvent) {
      if (box.current && !box.current.contains(event.target as Node)) setOpen(false);
    }
    function key(event: KeyboardEvent) {
      if (event.key === "Escape") setOpen(false);
    }
    document.addEventListener("mousedown", away);
    document.addEventListener("keydown", key);
    return () => {
      document.removeEventListener("mousedown", away);
      document.removeEventListener("keydown", key);
    };
  }, [open, setOpen, box]);
}

/** A filter button that opens a menu of choices, with a tick on the current one. */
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
  const [open, setOpen] = useState(false);
  const box = useRef<HTMLDivElement>(null);
  const current = options.find((option) => option.id === value)?.label ?? value;
  useCloseOnAway(open, setOpen, box);

  return (
    <div className={styles.menuBox} ref={box}>
      <button
        type="button"
        className={styles.filterButton}
        aria-haspopup="menu"
        aria-expanded={open}
        aria-label={label}
        onClick={() => setOpen((shown) => !shown)}
      >
        <span>{current}</span>
        <span className={styles.caret} aria-hidden="true" />
      </button>
      {open && (
        <div role="menu" className={styles.menu} aria-label={label}>
          {options.map((option) => (
            <button
              key={option.id}
              type="button"
              role="menuitemradio"
              aria-checked={option.id === value}
              className={option.id === value ? `${styles.menuItem} ${styles.menuCurrent}` : styles.menuItem}
              onClick={() => {
                setOpen(false);
                onChange(option.id);
              }}
            >
              <span>{option.label}</span>
              {option.id === value && <span className={styles.tick}>✓</span>}
            </button>
          ))}
        </div>
      )}
    </div>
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
      <button
        type="button"
        className={styles.arrow}
        aria-label={`Move ${what} earlier`}
        disabled={busy || !canEarlier}
        onClick={() => onMove("earlier")}
      >
        ↑
      </button>
      <button
        type="button"
        className={styles.arrow}
        aria-label={`Move ${what} later`}
        disabled={busy || !canLater}
        onClick={() => onMove("later")}
      >
        ↓
      </button>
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
  const [open, setOpen] = useState(false);
  const box = useRef<HTMLDivElement>(null);
  useCloseOnAway(open, setOpen, box);

  return (
    <div className={styles.menuBox} ref={box}>
      <button
        type="button"
        className={styles.menuLink}
        aria-haspopup="menu"
        aria-expanded={open}
        disabled={busy}
        onClick={() => setOpen((value) => !value)}
      >
        Change category
        <Icon name="expanded" />
      </button>
      {open && (
        <div role="menu" className={styles.menu}>
          {categories.map((category) => (
            <button
              key={category.id}
              type="button"
              role="menuitemradio"
              aria-checked={category.id === current}
              className={category.id === current ? `${styles.menuItem} ${styles.menuCurrent}` : styles.menuItem}
              onClick={() => {
                setOpen(false);
                if (category.id !== current) onPick(category.id);
              }}
            >
              <span>{category.label}</span>
              {category.id === current && <span className={styles.tick}>✓</span>}
            </button>
          ))}
        </div>
      )}
    </div>
  );
}
