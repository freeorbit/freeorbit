import { memo, useCallback, useMemo, useRef, useState } from "react";

import { Button, Checkbox, Select, TextField, Panel } from "@freeorbit/ui-kit";

import { sameRow } from "../../../parts/sameRow.ts";
import { dollars, guides, services, ticked, type PickRow } from "./guidesText.ts";
import styles from "./Guides.module.css";

/** Rows in their order, grouped by category, as the checklist groups them (GM-36.2). */
function groups(rows: PickRow[]): { id: string; label: string; rows: PickRow[] }[] {
  const out: { id: string; label: string; rows: PickRow[] }[] = [];
  for (const row of rows) {
    const last = out[out.length - 1];
    if (last && last.id === row.categoryId) last.rows.push(row);
    else out.push({ id: row.categoryId, label: row.category, rows: [row] });
  }
  return out;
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
  onFetch,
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
  onFetch: () => void;
}) {
  const [search, setSearch] = useState("");
  const [category, setCategory] = useState("");
  const categories = useMemo(() => groups(rows).map((group) => ({ value: group.id, label: group.label })), [rows]);
  const shown = useMemo(() => {
    const words = search.trim().toLowerCase();
    return rows.filter((row) => (category === "" || row.categoryId === category) && row.name.toLowerCase().includes(words));
  }, [rows, category, search]);
  const shownGroups = useMemo(() => groups(shown), [shown]);
  // One handler for every row, so a tick or a re-read redraws only the rows that changed (PERF-014).
  const latest = useRef({ onTick, onAskDelete });
  latest.current = { onTick, onAskDelete };
  const tickOne = useCallback(
    (organization: string, on: boolean) => latest.current.onTick([{ organization, ticked: on }]),
    [],
  );
  const askDelete = useCallback(
    (organization: string, on: boolean) => latest.current.onAskDelete?.(organization, on),
    [],
  );
  const total = ticked(rows);
  const open = (list: PickRow[]) => list.filter((row) => row.held === null);
  const tickAll = (list: PickRow[], on: boolean) =>
    onTick(open(list).map((row) => ({ organization: row.organization, ticked: on })));

  return (
    <>
      <div className={styles.filters}>
        <TextField
          aria-label="Search services"
          placeholder={`Search ${services(rows.length)}`}
          value={search}
          onChange={(event) => setSearch(event.target.value)}
        />
        <Select
          label="Category"
          options={[{ value: "", label: "All categories" }, ...categories]}
          value={category}
          onChange={setCategory}
        />
      </div>
      {kind === "check" && (
        <p className={styles.lead}>
          Guides checked more than 12 months ago, or ones you flagged. Claude gets the current steps and may answer that
          they still match: then only the checked date changes. Your own guides are never listed.
        </p>
      )}
      {kind === "find" && firstOpen && (
        <p className={styles.lead}>
          After your first scan: {withGuide} services already have our guide. These {rows.length} do not, in your
          checklist's order. The most important are ticked up to your cap. Newsletters are not listed, since their
          unsubscribe link comes from your mail.
        </p>
      )}
      <Panel className={styles.listPanel}>
        <div className={styles.tickBar}>
          <Button variant="text" size="small" disabled={busy} onClick={() => tickAll(shown, true)}>
            Tick all
          </Button>
          <Button variant="text" size="small" disabled={busy} onClick={() => tickAll(shown, false)}>
            Tick none
          </Button>
          <span className={styles.push}>Estimates are per service</span>
        </div>
        <div className={styles.scroll}>
          {shownGroups.map((group) => {
            const live = open(group.rows);
            const on = live.filter((row) => row.ticked).length;
            return (
              <div key={group.id} role="group" aria-label={group.label}>
                <div className={styles.groupRow}>
                  <Checkbox
                    checked={live.length > 0 && on === live.length}
                    disabled={busy || live.length === 0}
                    onChange={(event) => tickAll(group.rows, event.target.checked)}
                  >
                    <span className={styles.strong}>
                      {group.label} · {on} of {live.length} ticked
                    </span>
                  </Checkbox>
                  <span className={styles.cost}>{dollars(ticked(group.rows).cents)}</span>
                </div>
                {group.rows.map((row) => (
                  <PickItem
                    key={row.organization}
                    row={row}
                    busy={busy}
                    onTick={tickOne}
                    onAskDelete={onAskDelete ? askDelete : undefined}
                  />
                ))}
              </div>
            );
          })}
          {shown.length === 0 && <p className={styles.empty}>No service matches.</p>}
        </div>
        <div className={styles.foot}>
          <span className={styles.strong}>{services(total.count)} ticked</span>
          <span className={styles.secondary}>
            about {dollars(total.cents)} · {kind === "check" ? "checking costs less than a new guide" : "an estimate"}
          </span>
          <span className={styles.secondary}>Cap {dollars(capCents)}</span>
          <Button variant="primary" disabled={busy || total.count === 0} onClick={onFetch} className={styles.push}>
            {kind === "check" ? "Check" : "Fetch"} {guides(total.guides)}
          </Button>
        </div>
      </Panel>
    </>
  );
}

type PickItemProps = {
  row: PickRow;
  busy: boolean;
  onTick: (organization: string, on: boolean) => void;
  onAskDelete?: (organization: string, on: boolean) => void;
};

/** One service to tick. Each read makes new rows, so it compares what it shows (PERF-014). */
const PickItem = memo(function PickItem({ row, busy, onTick, onAskDelete }: PickItemProps) {
  return (
    <div className={row.held ? styles.rowHeld : styles.row}>
      <div className={styles.pickCell}>
        <Checkbox
          checked={row.ticked && row.held === null}
          disabled={busy || row.held !== null}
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
            disabled={busy}
            onClick={() => onAskDelete(row.organization, !row.deleteAsked)}
          >
            {row.deleteAsked ? "Don't ask Delete account" : "+ Delete account"}
          </Button>
        )}
      </div>
      <span className={styles.category}>{row.category}</span>
      <span className={styles.cost}>about {dollars(row.estimateCents)}</span>
    </div>
  );
}, samePickItem);

function samePickItem(a: PickItemProps, b: PickItemProps): boolean {
  return a.busy === b.busy && a.onTick === b.onTick && a.onAskDelete === b.onAskDelete && sameRow(a.row, b.row);
}
