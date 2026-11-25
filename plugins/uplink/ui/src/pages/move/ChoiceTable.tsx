import { useId, type ReactNode } from "react";

import { Checkbox, Table, TableRow, TableTick } from "@freeorbit/ui-kit";

import styles from "./MoveSteps.module.css";

/** One folder or calendar: ticked in or left out, and two more cells. */
export type ChoiceRow = { name: string; included: boolean; cells: [ReactNode, ReactNode] };

/**
 * gm-move-imap-ready, gm-move-guided, gm-move-calendar: the folders or
 * calendars a step copies, each ticked in or left out (D-DS-141). A left-out
 * row is muted. Its name is the checkbox's label, so a click on it ticks.
 */
export function ChoiceTable({
  head,
  rows,
  busy,
  onToggle,
}: {
  head: [string, string, string];
  rows: ChoiceRow[];
  busy: boolean;
  onToggle: (row: ChoiceRow) => void;
}) {
  return (
    <Table className={styles.table}>
      <thead>
        <tr>
          <TableTick head />
          {head.map((label) => (
            <th key={label}>{label}</th>
          ))}
        </tr>
      </thead>
      <tbody>
        {rows.map((row) => (
          <Row key={row.name} row={row} busy={busy} onToggle={onToggle} />
        ))}
      </tbody>
    </Table>
  );
}

function Row({ row, busy, onToggle }: { row: ChoiceRow; busy: boolean; onToggle: (row: ChoiceRow) => void }) {
  const id = useId();
  return (
    <TableRow muted={!row.included}>
      <TableTick>
        <Checkbox id={id} checked={row.included} disabled={busy} onChange={() => onToggle(row)} />
      </TableTick>
      <td>
        <label htmlFor={id} className={styles.choiceName}>
          {row.name}
        </label>
      </td>
      <td>{row.cells[0]}</td>
      <td>{row.cells[1]}</td>
    </TableRow>
  );
}
