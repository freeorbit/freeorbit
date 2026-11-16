import { useMemo, useState } from "react";

import type { FindRow } from "@freeorbit/plugin-client";
import { Button, Checkbox, Select, TextField, Panel } from "@freeorbit/ui-kit";

import { TASK_LABELS, dollars, services, ticked } from "./guidesText.ts";
import styles from "./Guides.module.css";

/** A row's line: why it is listed, then the tasks a run would ask. */
function why(row: FindRow): string {
  if (row.held) return `${row.held} · not listed for fetching`;
  const tasks = row.tasks.map((task) => TASK_LABELS[task] ?? task).join(", ");
  return row.why === "No guide" ? `No guide · ${tasks}` : row.why;
}

/** Rows in their order, grouped by category, as the checklist groups them (GM-36.2). */
function groups(rows: FindRow[]): { id: string; label: string; rows: FindRow[] }[] {
  const out: { id: string; label: string; rows: FindRow[] }[] = [];
  for (const row of rows) {
    const last = out[out.length - 1];
    if (last && last.id === row.categoryId) last.rows.push(row);
    else out.push({ id: row.categoryId, label: row.category, rows: [row] });
  }
  return out;
}

// gm-guides-find. Find new, in the checklist's order, ticked up to the cap
// (GM-36). Nothing is sent until Fetch (GM-36.8).
export function FindNew({
  rows,
  capCents,
  withGuide,
  firstOpen,
  busy,
  onTick,
  onFetch,
}: {
  rows: FindRow[];
  capCents: number;
  withGuide: number;
  /** Nothing fetched yet: the lead says what the list is (GM-35.3). */
  firstOpen: boolean;
  busy: boolean;
  onTick: (changes: { organization: string; ticked: boolean }[]) => void;
  onFetch: () => void;
}) {
  const [search, setSearch] = useState("");
  const [category, setCategory] = useState("");
  const categories = useMemo(() => groups(rows).map((group) => ({ value: group.id, label: group.label })), [rows]);
  const shown = rows.filter(
    (row) =>
      (category === "" || row.categoryId === category) && row.name.toLowerCase().includes(search.trim().toLowerCase()),
  );
  const total = ticked(rows);
  const open = (list: FindRow[]) => list.filter((row) => row.held === null);
  const tickAll = (list: FindRow[], on: boolean) =>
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
      {firstOpen && (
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
          {groups(shown).map((group) => {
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
                  <div key={row.organization} className={row.held ? styles.rowHeld : styles.row}>
                    <Checkbox
                      checked={row.ticked && row.held === null}
                      disabled={busy || row.held !== null}
                      onChange={(event) =>
                        onTick([
                          {
                            organization: row.organization,
                            ticked: event.target.checked,
                          },
                        ])
                      }
                    >
                      <span className={styles.name}>{row.name}</span>
                      <span className={styles.why}>{why(row)}</span>
                    </Checkbox>
                    <span className={styles.category}>{row.category}</span>
                    <span className={styles.cost}>about {dollars(row.estimateCents)}</span>
                  </div>
                ))}
              </div>
            );
          })}
          {shown.length === 0 && <p className={styles.empty}>No service matches.</p>}
        </div>
        <div className={styles.foot}>
          <span className={styles.strong}>{services(total.count)} ticked</span>
          <span className={styles.secondary}>about {dollars(total.cents)} · an estimate</span>
          <span className={styles.secondary}>Cap {dollars(capCents)}</span>
          <Button variant="primary" disabled={busy || total.count === 0} onClick={onFetch} className={styles.push}>
            Fetch {total.count === 1 ? "1 guide" : `${total.count} guides`}
          </Button>
        </div>
      </Panel>
    </>
  );
}
