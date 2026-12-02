import { useCallback, useState, type HTMLAttributes, type Key, type ReactNode } from "react";

import { WindowedRows } from "../../layout/WindowedRows/WindowedRows.tsx";
import { Icon } from "../Icon/Icon.tsx";
import styles from "./ListGroup.module.css";

/** One group of a grouped list: its name, what its head shows, and its rows. */
export interface RowGroup<T> {
  id: string;
  /** The group's name, for its head and for a screen reader. */
  label: string;
  /** Drawn after the name in the head, such as Suggested first. */
  mark?: ReactNode;
  /** Shown at the end of the head, such as a count. */
  count?: ReactNode;
  /** Takes the place of the name and count in the head, such as a tick for the group or reorder arrows. */
  head?: ReactNode;
  items: T[];
}

type Entry<T> = { head: RowGroup<T> } | { group: RowGroup<T>; item: T };

/**
 * A grouped list in one Rows frame (D-DS-145, D-DS-146): each group's head is
 * a tinted row, with a chevron that opens and closes the group, and its rows
 * follow with a line between every row. `head` and `foot` are strips inside
 * the frame, above and below the rows, such as Tick all, or a total.
 *
 * The heads and rows are one windowed list (D-DS-138, PERF-WINDOW), so only
 * those in view of the scroll box are built, and a page of short groups that
 * passes 200 rows in all is windowed as one (PERF-079). A closed group's rows
 * leave the list. `indent` sets the rows in under the group's name. Without
 * `onToggleGroup`, no group closes, as when the heads take reorder arrows.
 */
export function ListGroup<T>({
  groups,
  collapsed,
  onToggleGroup,
  rowKey,
  renderRow,
  estimate,
  reveal,
  indent = false,
  head,
  foot,
  empty,
  className,
  bodyClassName,
  ...rest
}: {
  groups: RowGroup<T>[];
  collapsed?: ReadonlySet<string>;
  onToggleGroup?: (id: string) => void;
  rowKey: (item: T) => Key;
  renderRow: (item: T, group: RowGroup<T>) => ReactNode;
  /** About how tall one row is, in pixels, until it is measured. */
  estimate: number;
  /** The key of a row to scroll into view whenever it changes, such as the selected row. */
  reveal?: Key;
  indent?: boolean;
  head?: ReactNode;
  foot?: ReactNode;
  /** Shown in the frame when no group has a row. */
  empty?: ReactNode;
  className?: string;
  /** For the rows' box, such as `overflow-y: auto` and a height, so the strips stay in view. */
  bodyClassName?: string;
} & Omit<HTMLAttributes<HTMLElement>, "children" | "className" | "style">) {
  const entries: Entry<T>[] = [];
  for (const group of groups) {
    entries.push({ head: group });
    if (!collapsed?.has(group.id)) for (const item of group.items) entries.push({ group, item });
  }
  const none = groups.every((group) => group.items.length === 0);
  // The frame, its strips and its rows' box are WindowedRows' (MOD-321); a
  // group's head and its rows are entries of the one windowed list.
  return (
    <WindowedRows
      {...rest}
      className={[styles.group, indent && styles.indent, className].filter(Boolean).join(" ")}
      bodyClassName={bodyClassName}
      head={head}
      foot={foot}
      items={none && empty !== undefined ? [] : entries}
      empty={empty !== undefined ? <div className={styles.empty}>{empty}</div> : undefined}
      rowKey={(entry) => ("head" in entry ? `head:${entry.head.id}` : rowKey(entry.item))}
      estimate={estimate}
      reveal={reveal}
      renderRow={(entry) =>
        "head" in entry ? (
          <GroupHead group={entry.head} open={!collapsed?.has(entry.head.id)} onToggle={onToggleGroup} />
        ) : (
          renderRow(entry.item, entry.group)
        )
      }
    />
  );
}

/** A group's head: its chevron, then its name and count, or what the page puts there. */
function GroupHead<T>({ group, open, onToggle }: { group: RowGroup<T>; open: boolean; onToggle?: (id: string) => void }) {
  return (
    <div className={styles.head}>
      {onToggle && (
        <button
          type="button"
          className={styles.toggle}
          aria-expanded={open}
          aria-label={`${open ? "Hide" : "Show"} ${group.label}`}
          onClick={() => onToggle(group.id)}
        >
          <Icon name={open ? "expanded" : "next"} size="small" />
        </button>
      )}
      {group.head ?? (
        <>
          <span className={styles.label}>
            {group.label}
            {group.mark}
          </span>
          {group.count !== undefined && <span className={styles.count}>{group.count}</span>}
        </>
      )}
    </div>
  );
}

/**
 * The groups shut in a grouped list, a toggle for one, for `collapsed` and
 * `onToggleGroup`, and `open`, which opens one that holds a row the page
 * goes to (MOD-324).
 */
export function useShutGroups(): [ReadonlySet<string>, (id: string) => void, (id: string) => void] {
  const [shut, setShut] = useState<ReadonlySet<string>>(() => new Set());
  const toggle = useCallback(
    (id: string) =>
      setShut((was) => {
        const next = new Set(was);
        if (!next.delete(id)) next.add(id);
        return next;
      }),
    [],
  );
  const open = useCallback(
    (id: string) =>
      setShut((was) => {
        if (!was.has(id)) return was;
        const next = new Set(was);
        next.delete(id);
        return next;
      }),
    [],
  );
  return [shut, toggle, open];
}
