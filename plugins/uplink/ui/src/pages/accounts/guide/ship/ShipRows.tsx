import { memo, useId, useRef } from "react";

import type { ShipRow } from "@freeorbit/plugin-client/dev-bindings";
import { Button, Checkbox, Placeholder, Status, Table, TableGap, TableRow, TableTick, useRowWindow, useStableCallback } from "@freeorbit/ui-kit";
import { counted } from "@freeorbit/ui-kit/format";

import { changeLabel, changeState, dayLabel, rowLine } from "./shipList.ts";
import styles from "./Ship.module.css";

// gm-guides-shiplist's table: each service with its tasks, where its guides
// came from, its file's change and date, and the services that still match
// ours, counted (GM-41.14, GM-41.16, GM-41.22). Developer build only.
export function ShipRows({
  rows,
  matching,
  showMatching,
  ticked,
  onTick,
  onShowMatching,
}: {
  rows: ShipRow[];
  matching: number;
  showMatching: boolean;
  ticked: Set<string>;
  onTick: (organizations: string[], on: boolean) => void;
  onShowMatching: (show: boolean) => void;
}) {
  // With Show them on, the rows are every checked found guide, up to 600:
  // only those in view are built, and a tick redraws its own row (PERF-080).
  const body = useRef<HTMLTableSectionElement>(null);
  const slots = useRowWindow(rows.length, body, 58);
  const tick = useStableCallback(onTick);
  const writable = rows.filter((row) => row.preview).map((row) => row.organization);
  const allTicked = writable.length > 0 && writable.every((org) => ticked.has(org));
  if (rows.length === 0 && matching === 0) {
    return (
      <Placeholder state="empty" icon="done" title="Nothing to add">
        No checked guide would change your copy.
      </Placeholder>
    );
  }
  return (
    <Table named={false}>
      <thead>
        <tr>
          <TableTick head>
            <Checkbox aria-label="Tick every service" checked={allTicked} onChange={(event) => onTick(writable, event.currentTarget.checked)} />
          </TableTick>
          <th>Service</th>
          <th className={styles.file}>File</th>
          <th className={styles.when} />
        </tr>
      </thead>
      <tbody ref={body}>
        <TableGap height={slots.before} columns={4} />
        {slots.shown.map((slot) => {
          const row = rows[slot.index];
          if (!row) return null;
          return <ShipLine key={row.organization} index={slot.index} measure={slots.measure} row={row} ticked={ticked.has(row.organization)} onTick={tick} />;
        })}
        <TableGap height={slots.after} columns={4} />
        {matching > 0 && (
          <TableRow muted>
            <td colSpan={4}>
              <div className={styles.shipMatching}>
                <span>
                  {counted(matching, "service still matches our guides", "services still match our guides")}: only{" "}
                  {matching === 1 ? "its" : "their"} checked date would change.
                </span>
                <Button size="small" onClick={() => onShowMatching(!showMatching)}>
                  {showMatching ? "Hide them" : "Show them"}
                </Button>
              </div>
            </td>
          </TableRow>
        )}
      </tbody>
    </Table>
  );
}

/** One service: its name labels its checkbox, so a click on it ticks. */
const ShipLine = memo(function ShipLine({
  index,
  measure,
  row,
  ticked,
  onTick,
}: {
  index: number;
  measure: (node: Element | null) => void;
  row: ShipRow;
  ticked: boolean;
  onTick: (organizations: string[], on: boolean) => void;
}) {
  const id = useId();
  return (
    <tr data-index={index} ref={measure}>
      <TableTick>
        <Checkbox id={id} disabled={!row.preview} checked={ticked} onChange={(event) => onTick([row.organization], event.currentTarget.checked)} />
      </TableTick>
      <td className={styles.service}>
        <label htmlFor={id}>
          <span className={styles.strong}>{row.name}</span> <span className={styles.secondary}>{row.category}</span>
        </label>
        <br />
        <span className={styles.small}>{rowLine(row)}</span>
      </td>
      <td>
        {row.preview ? (
          <Status state={changeState(row.preview.change)}>{changeLabel(row.preview.change)}</Status>
        ) : (
          <Status state="failed">Not written</Status>
        )}
      </td>
      <td className={`${styles.when} ${styles.secondary}`}>{row.preview ? dayLabel(row.preview) : row.problem}</td>
    </tr>
  );
});
