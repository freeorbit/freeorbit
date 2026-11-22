import type { ShipRow } from "@freeorbit/plugin-client/dev-bindings";
import { Button, Checkbox, Placeholder, Status } from "@freeorbit/ui-kit";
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
  const writable = rows.filter((row) => row.preview).map((row) => row.organization);
  const allTicked = writable.length > 0 && writable.every((org) => ticked.has(org));
  return (
    <>
      <div className={styles.shipHead}>
        <Checkbox aria-label="Tick every service" checked={allTicked} onChange={(event) => onTick(writable, event.currentTarget.checked)} />
        <span>Service</span>
        <span>File</span>
        <span />
      </div>
      {rows.length === 0 && (
        <Placeholder state="empty" icon="done" title="Nothing to add">
          No checked guide would change your copy.
        </Placeholder>
      )}
      {rows.map((row) => (
        <label key={row.organization} className={styles.shipRow}>
          <Checkbox
            disabled={!row.preview}
            checked={ticked.has(row.organization)}
            onChange={(event) => onTick([row.organization], event.currentTarget.checked)}
          />
          <span>
            <span className={styles.strong}>{row.name}</span> <span className={styles.secondary}>{row.category}</span>
            <br />
            <span className={styles.small}>{rowLine(row)}</span>
          </span>
          {row.preview ? (
            <Status state={changeState(row.preview.change)}>{changeLabel(row.preview.change)}</Status>
          ) : (
            <Status state="failed">Not written</Status>
          )}
          <span className={styles.secondary}>{row.preview ? dayLabel(row.preview) : row.problem}</span>
        </label>
      ))}
      {matching > 0 && (
        <div className={styles.shipMatching}>
          <span>
            {counted(matching, "service still matches our guides", "services still match our guides")}: only {matching === 1 ? "its" : "their"}{" "}
            checked date would change.
          </span>
          <Button size="small" onClick={() => onShowMatching(!showMatching)}>
            {showMatching ? "Hide them" : "Show them"}
          </Button>
        </div>
      )}
    </>
  );
}
