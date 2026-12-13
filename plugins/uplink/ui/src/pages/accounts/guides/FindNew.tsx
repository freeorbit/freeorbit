import { memo, useCallback, useMemo } from "react";

import type { RunTask, TaskPicks } from "@freeorbit/plugin-client";

import { Button, Checkbox, counted, grouped, ListGroup, Placeholder, Row, rowsEnd, runsBy, Select, TextField, useLatest, useShutGroups } from "@freeorbit/ui-kit";

import { sameRow } from "../../../parts/sameRow.ts";
import { dollars } from "../../../text/format.ts";
import { guides, services, ticked, type PickRow } from "./guidesText.ts";
import text from "../accountsText.module.css";
import styles from "./Guides.module.css";

/** Rows in their order, grouped by category, as the checklist groups them (GM-36.2). */
function groups(rows: PickRow[]): { id: string; label: string; rows: PickRow[] }[] {
  return runsBy(rows, (row) => row.categoryId, (row) => row.category);
}

/** The group the services that are not key fold into, after the key categories (GM-35.3, D-GM-237). */
const OTHER = "other";

/** Key services by category, then the rest as one Other services group, which starts folded. */
function foldedGroups(rows: PickRow[]): { id: string; label: string; rows: PickRow[] }[] {
  const other = rows.filter((row) => !row.key);
  const key = groups(rows.filter((row) => row.key));
  return other.length > 0 ? [...key, { id: OTHER, label: "Other services", rows: other }] : key;
}

// gm-guides-find, gm-guides-check. Find new or Check existing, in the
// checklist's order, ticked up to the cap (GM-36, GM-39). Nothing is sent
// until Fetch or Check (GM-36.8).
export function FindNew({
  kind = "find",
  rows,
  capCents,
  withGuide,
  firstOpen,
  busy,
  onTick,
  onAskDelete,
  taskPicks,
  onPickTask,
  onFetch,
  search,
  category,
}: {
  /** Find new, or Check existing, which checks guides the user has (GM-39). */
  kind?: "find" | "check";
  rows: PickRow[];
  capCents: number;
  withGuide: number;
  /** Nothing fetched yet: the lead says what the list is (GM-35.3). */
  firstOpen: boolean;
  busy: boolean;
  onTick: (changes: { organization: string; ticked: boolean }[]) => void;
  /** Ask Delete account for one service, or stop (GM-36.4). */
  onAskDelete?: (organization: string, on: boolean) => void;
  /** The tasks the run asks, for every ticked service (GM-36.12); Find new only. */
  taskPicks?: TaskPicks;
  onPickTask?: (task: RunTask, on: boolean) => void;
  onFetch: () => void;
  /** The search and category the view row holds (D-DS-053). */
  search: string;
  category: string;
}) {
  const shown = useMemo(() => {
    const words = search.trim().toLowerCase();
    return rows.filter((row) => (category === "" || row.categoryId === category) && row.name.toLowerCase().includes(words));
  }, [rows, category, search]);
  const shownGroups = useMemo(() => foldedGroups(shown), [shown]);
  // One handler for every row, so a tick or a re-read redraws only the rows that changed (PERF-014).
  const latest = useLatest({ onTick, onAskDelete });
  const tickOne = useCallback(
    (organization: string, on: boolean) => latest.current.onTick([{ organization, ticked: on }]),
    [],
  );
  const askDelete = useCallback(
    (organization: string, on: boolean) => latest.current.onAskDelete?.(organization, on),
    [],
  );
  const tickAll = (list: PickRow[], on: boolean) =>
    onTick(openRows(list).map((row) => ({ organization: row.organization, ticked: on })));

  // Other services starts folded: for it, being in `toggled` means opened (D-GM-237).
  const [toggled, toggle] = useShutGroups();
  const closed = useMemo(() => {
    const next = new Set(toggled);
    if (!next.delete(OTHER)) next.add(OTHER);
    return next;
  }, [toggled]);

  return (
    <>
      <Lead kind={kind} firstOpen={firstOpen} withGuide={withGuide} count={rows.length} />
      <div className={styles.listPanel}>
        {/* One frame for every group (D-DS-145): Tick all in its head strip, a
            tinted head per category, and only the rows in view built, as one
            list, so 600 services cost a screenful (PERF-075, PERF-079). */}
        <ListGroup
          className={styles.groups}
          bodyClassName={styles.scroll}
          indent
          head={
            <>
              {/* Tick all ticks key services only; Other services by its own tick (D-GM-239). */}
              <Button variant="text" size="small" disabled={busy} onClick={() => tickAll(shown.filter((row) => row.key), true)}>
                Tick all
              </Button>
              <Button variant="text" size="small" disabled={busy} onClick={() => tickAll(shown, false)}>
                Tick none
              </Button>
              {taskPicks && onPickTask && <AskFor picks={taskPicks} busy={busy} onPick={onPickTask} />}
              <span className={rowsEnd}>Estimates are per service</span>
            </>
          }
          collapsed={closed}
          onToggleGroup={toggle}
          groups={shownGroups.map((group) => ({
            id: group.id,
            label: group.label,
            head: <GroupHead label={group.label} rows={group.rows} busy={busy} onTickAll={tickAll} />,
            items: group.rows,
          }))}
          rowKey={(row) => row.organization}
          estimate={52}
          renderRow={(row) => (
            <PickItem row={row} showCategory={kind === "check" || !row.key} onTick={tickOne} onAskDelete={onAskDelete ? askDelete : undefined} />
          )}
          empty={<NoRows kind={kind} none={rows.length === 0} />}
        />
        <PickFoot kind={kind} rows={rows} capCents={capCents} busy={busy} onFetch={onFetch} />
      </div>
    </>
  );
}

/** The run's tasks, for every ticked service (GM-36.12, D-GM-223). Typed by
 * the backend's RunTask, so no other task can be offered (MOD-345). */
const ASK_FOR: { task: RunTask; key: keyof TaskPicks; label: string }[] = [
  { task: "change-email", key: "changeEmail", label: "Change email" },
  { task: "other-emails", key: "otherEmails", label: "Other emails" },
  { task: "delete-account", key: "deleteAccount", label: "Delete account" },
];

// gm-guides-find: Ask for, in the list's head strip.
function AskFor({ picks, busy, onPick }: { picks: TaskPicks; busy: boolean; onPick: (task: RunTask, on: boolean) => void }) {
  return (
    <span className={styles.askFor}>
      <span className={text.secondary}>Ask for</span>
      {ASK_FOR.map(({ task, key, label }) => (
        <Checkbox key={task} checked={picks[key]} disabled={busy} onChange={(event) => onPick(task, event.target.checked)}>
          {label}
        </Checkbox>
      ))}
    </span>
  );
}

/** An empty list: nothing for this view to list, or nothing the search and category leave. */
function NoRows({ kind, none }: { kind: "find" | "check"; none: boolean }) {
  if (!none) {
    return (
      <Placeholder state="empty" icon="search" title="No service matches">
        Change the search or the category.
      </Placeholder>
    );
  }
  return (
    <Placeholder state="empty" icon="checkCopy" title={kind === "check" ? "Nothing to check" : "Nothing to find"}>
      {kind === "check" ? "No guide is old or flagged." : "No service is waiting for a guide."}
    </Placeholder>
  );
}

/** The line above the list: what Check existing lists, or what a first Find new is (GM-35.3). */
function Lead({
  kind,
  firstOpen,
  withGuide,
  count,
}: {
  kind: "find" | "check";
  firstOpen: boolean;
  withGuide: number;
  count: number;
}) {
  if (kind === "check") {
    return (
      <p className={styles.lead}>
        Guides checked more than 12 months ago, or ones you flagged. Claude gets the current steps and may answer that
        they still match: then only the checked date changes. Your own guides are never listed.
      </p>
    );
  }
  if (!firstOpen) return null;
  return (
    <p className={styles.lead}>
      After your first scan: {counted(withGuide, "service already has", "services already have")} our guide.{" "}
      {count === 1 ? "This one does not" : `These ${grouped(count)} do not`}, grouped as your checklist is. Key services come first, the highest
      scores ticked up to your cap; the rest wait under Other services, unticked. Newsletters are not listed, since their
      unsubscribe link comes from your mail.
    </p>
  );
}

/** The rows a tick can change: those not held. */
function openRows(list: PickRow[]): PickRow[] {
  return list.filter((row) => row.held === null);
}

/** The categories a list's rows fall in, for its category menu. */
export function categoryOptions(rows: PickRow[]): { value: string; label: string }[] {
  return groups(rows).map((group) => ({ value: group.id, label: group.label }));
}

/** The list's search by name and its category, on the view row (D-DS-053). */
export function Filters({
  count,
  search,
  onSearch,
  categories,
  category,
  onCategory,
}: {
  count: number;
  search: string;
  onSearch: (next: string) => void;
  categories: { value: string; label: string }[];
  category: string;
  onCategory: (next: string) => void;
}) {
  return (
    <div className={styles.filters}>
      <TextField
        aria-label="Search services"
        placeholder={`Search ${services(count)}`}
        value={search}
        onChange={(event) => onSearch(event.target.value)}
      />
      <Select
        label="Category"
        options={[{ value: "", label: "All categories" }, ...categories]}
        value={category}
        onChange={onCategory}
      />
    </div>
  );
}

/** A category's header: tick or untick its open rows, with their ticked total. */
function GroupHead({
  label,
  rows,
  busy,
  onTickAll,
}: {
  label: string;
  rows: PickRow[];
  busy: boolean;
  onTickAll: (list: PickRow[], on: boolean) => void;
}) {
  const live = openRows(rows);
  const on = live.filter((row) => row.ticked).length;
  return (
    <>
      <Checkbox
        className={styles.groupTick}
        checked={live.length > 0 && on === live.length}
        disabled={busy || live.length === 0}
        onChange={(event) => onTickAll(rows, event.target.checked)}
      >
        <span className={text.strong}>
          {label} · {on} of {live.length} ticked
        </span>
      </Checkbox>
      <span className={styles.cost}>{dollars(ticked(rows).cents)}</span>
    </>
  );
}

/** The list's foot: what is ticked, its estimate, the cap, and Fetch or Check (GM-36.6). */
function PickFoot({
  kind,
  rows,
  capCents,
  busy,
  onFetch,
}: {
  kind: "find" | "check";
  rows: PickRow[];
  capCents: number;
  busy: boolean;
  onFetch: () => void;
}) {
  const total = ticked(rows);
  return (
    <div className={styles.foot}>
      <span className={text.strong}>{services(total.count)} ticked</span>
      <span className={text.secondary}>
        about {dollars(total.cents)} · {kind === "check" ? "checking costs less than a new guide" : "an estimate"}
      </span>
      <span className={text.secondary}>Cap {dollars(capCents)}</span>
      <Button variant="primary" disabled={busy || total.count === 0} onClick={onFetch} className={styles.push}>
        {kind === "check" ? "Check" : "Fetch"} {guides(total.guides)}
      </Button>
    </div>
  );
}

// A row takes no busy flag: a tick sets busy and clears it, which redrew
// every row twice a tick (PERF-063). A tick names its state, so a second one
// while the first runs is safe.
type PickItemProps = {
  row: PickRow;
  /** Check existing keeps the category column; Find new's group head says it (D-DS-152). */
  showCategory: boolean;
  onTick: (organization: string, on: boolean) => void;
  onAskDelete?: (organization: string, on: boolean) => void;
};

/** One service to tick. Each read makes new rows, so it compares what it shows (PERF-014). */
const PickItem = memo(function PickItem({ row, showCategory, onTick, onAskDelete }: PickItemProps) {
  return (
    <Row
      className={row.held ? styles.held : undefined}
      // The group's head names the category, and the column head says each
      // estimate is per service, so a row repeats neither (D-DS-152).
      trail={
        <>
          {showCategory && <span className={styles.category}>{row.category}</span>}
          <span className={styles.cost}>{showCategory ? "about " : ""}{dollars(row.estimateCents)}</span>
        </>
      }
    >
      <div className={styles.pickCell}>
        <Checkbox
          checked={row.ticked && row.held === null}
          disabled={row.held !== null}
          onChange={(event) => onTick(row.organization, event.target.checked)}
        >
          <span className={styles.name}>{row.name}</span>
          <span className={styles.why}>{row.line}</span>
        </Checkbox>
        {onAskDelete && (row.deleteOffered || row.deleteAsked) && (
          // gm-guides-find: Delete account added for this service only (GM-36.4).
          <Button
            variant="text"
            size="small"
            className={styles.deleteAsk}
            onClick={() => onAskDelete(row.organization, !row.deleteAsked)}
          >
            {row.deleteAsked ? "Don't ask Delete account" : "+ Delete account"}
          </Button>
        )}
      </div>
    </Row>
  );
}, samePickItem);

function samePickItem(a: PickItemProps, b: PickItemProps): boolean {
  return a.showCategory === b.showCategory && a.onTick === b.onTick && a.onAskDelete === b.onAskDelete && sameRow(a.row, b.row);
}
