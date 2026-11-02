import { useState } from "react";

import type { CheckRow, CopyView, MoveItem } from "@dealphabet/plugin-client";
import { Button, Pill } from "@dealphabet/ui-kit";

import { StepHelp } from "../../StepHelp.tsx";
import { CopyCheckRows } from "./Copy.tsx";
import { copyResult } from "./moveNotes.ts";
import { NAMES, savedCount } from "./MoveItemStep.tsx";
import styles from "./MoveSteps.module.css";

/** The check step: counts in the archive or the saved file beside the new provider's, and each difference to settle. */
export function MoveCheck({
  rows,
  copy,
  site,
  busy,
  onCount,
  onAccept,
  onBack,
  onCountAgain,
  onRetry,
  onAcceptFolder,
}: {
  rows: CheckRow[];
  copy: CopyView | null;
  site: string;
  busy: boolean;
  onCount: (item: MoveItem, count: number | null) => void;
  onAccept: (item: MoveItem) => void;
  onBack: (item: MoveItem) => void;
  onCountAgain: () => void;
  onRetry: () => void;
  onAcceptFolder: (name: string) => void;
}) {
  const open = rows.filter((row) => row.result === "differs" && !row.accepted);
  const openFolders = (copy?.folders ?? []).filter(
    (f) => f.included && f.state === "copied" && f.counted != null && f.counted !== f.count && !f.accepted,
  );
  return (
    <div className={styles.pane}>
      <div className={styles.head}>
        <h2 className={styles.title}>Check the copy</h2>
        {open.length > 0 || openFolders.length > 0 || rows.some((r) => r.result === "waiting") ? (
          <Pill tone="waiting">Waiting on you</Pill>
        ) : (
          <Pill tone="progress">In progress</Pill>
        )}
        {copy && (
          <span className={styles.headAction}>
            <Button onClick={onCountAgain} disabled={busy || copy.running}>
              Count again
            </Button>
          </span>
        )}
      </div>
      <StepHelp stepId="move.check" title="About checking the copy">
        {copy
          ? `Each folder is counted in the archive and in the new mailbox, which this app reads. Counts can differ when ${site} turns away a message, or when mail already sat in that folder. Contacts and calendars are files you import, so you type their count.`
          : `The Gmail side is counted from the file this app saved. This app cannot read ${site}, so you type the count ${site} shows. Counts can differ when an import leaves out a message it cannot read, or merges two copies of one message.`}
      </StepHelp>
      <table className={styles.table}>
        <thead>
          <tr>
            <th>What</th>
            <th>{copy ? "In the archive" : "Saved from Gmail"}</th>
            <th>In {new Set(rows.map((row) => row.providerName ?? site)).size > 1 ? "the new provider" : (rows.find((row) => row.providerName)?.providerName ?? site)}</th>
            <th>Result</th>
          </tr>
        </thead>
        <tbody>
          {copy && <CopyCheckRows copy={copy} site={site} />}
          {rows.map((row) => {
            const saved = row.saved ?? null;
            return (
            <tr key={row.item} className={saved === null ? styles.muted : undefined}>
              <td className={styles.strong}>{NAMES[row.item]}</td>
              <td>{saved === null ? (row.skipped ? "Skipped" : "Not saved yet") : savedCount(row.item, saved)}</td>
              <td>
                {saved === null ? (
                  "Not counted"
                ) : (
                  <CountField
                    key={`${row.item}-${row.typed ?? ""}`}
                    label={`${NAMES[row.item]} count in ${row.providerName ?? site}`}
                    value={row.typed ?? null}
                    busy={busy}
                    onCommit={(n) => onCount(row.item, n)}
                  />
                )}
              </td>
              <td className={row.result === "same" ? styles.same : undefined}>
                {result(row, row.providerName ?? site)}
              </td>
            </tr>
            );
          })}
        </tbody>
      </table>
      {openFolders.map((folder) => (
        <div key={folder.name} className={styles.diff}>
          <div className={styles.strong}>
            {folder.name}: {copyResult(folder, site).replace(/\.$/, "")}
          </div>
          <p className={styles.quiet}>
            {folder.turnedAway > 0 ? `${folder.message} ` : ""}Retry copies only what is missing, or accept the
            difference and go on.
          </p>
          <div className={styles.row}>
            <Button onClick={onRetry} disabled={busy || copy?.running}>
              Retry the folder
            </Button>
            <Button variant="primary" onClick={() => onAcceptFolder(folder.name)} disabled={busy}>
              Accept and continue
            </Button>
          </div>
        </div>
      ))}
      {open.map((row) => {
        const diff = (row.typed ?? 0) - (row.saved ?? 0);
        return (
          <div key={row.item} className={styles.diff}>
            <div className={styles.strong}>
              {NAMES[row.item]}: {Math.abs(diff).toLocaleString()} {diff < 0 ? "fewer" : "more"} in{" "}
              {row.providerName ?? site}
            </div>
            <p className={styles.quiet}>
              Import the file again to retry, or accept the difference and go on. The check stays open until you
              choose.
            </p>
            <div className={styles.row}>
              <Button onClick={() => onBack(row.item)}>Back to {NAMES[row.item]}</Button>
              <Button variant="primary" onClick={() => onAccept(row.item)} disabled={busy}>
                Accept and continue
              </Button>
            </div>
          </div>
        );
      })}
      <p className={styles.footnote}>
        {copy
          ? `Type the contact and calendar totals ${site} shows once you have imported those files.`
          : `Type the totals ${site} shows once its import has finished.`}
      </p>
    </div>
  );
}

/** The Result cell for one item. */
function result(row: CheckRow, site: string) {
  switch (row.result) {
    case "same":
      return "Same.";
    case "waiting":
      return "Type the count.";
    case "differs": {
      const diff = (row.typed ?? 0) - (row.saved ?? 0);
      const text = `${Math.abs(diff).toLocaleString()} ${diff < 0 ? "fewer" : "more"} in ${site}.`;
      return row.accepted ? `${text} Accepted.` : text;
    }
    default:
      return row.skipped ? "Skipped." : "Not counted.";
  }
}

/** A count the user types, kept when they leave the field or press Enter. */
function CountField({
  label,
  value,
  busy,
  onCommit,
}: {
  label: string;
  value: number | null;
  busy: boolean;
  onCommit: (n: number | null) => void;
}) {
  const [text, setText] = useState(value === null ? "" : String(value));
  function commit() {
    const cleaned = text.replace(/[\s,.]/g, "");
    if (cleaned === "") {
      if (value !== null) onCommit(null);
      return;
    }
    if (!/^\d+$/.test(cleaned)) return;
    const n = Number(cleaned);
    if (n !== value) onCommit(n);
  }
  return (
    <input
      className={styles.count}
      aria-label={label}
      inputMode="numeric"
      value={text}
      disabled={busy}
      onChange={(event) => setText(event.target.value)}
      onBlur={commit}
      onKeyDown={(event) => {
        if (event.key === "Enter") commit();
      }}
    />
  );
}
