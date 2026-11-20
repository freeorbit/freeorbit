import { useEffect, useRef, useState, type ReactNode } from "react";

import type { CheckRow, CopyView, MoveItem } from "@freeorbit/plugin-client";
import { Button, Icon, Panel, Pill, Status, TextField } from "@freeorbit/ui-kit";

import { StepHelp } from "../../parts/StepHelp.tsx";
import { CopyCheckRows } from "./Copy.tsx";
import { copyResult, NAMES } from "./moveNotes.ts";
import { savedCount } from "./MoveItemStep.tsx";
import { checkPill, openDifferences } from "./moveSteps.ts";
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
  const open = openDifferences(rows, copy);
  const pill = checkPill(rows, copy);
  return (
    <div className={styles.pane}>
      <div className={styles.head}>
        <h2 className={styles.title}>Check the copy</h2>
        <Pill tone={pill.tone}>{pill.label}</Pill>
        {copy && (
          <span className={styles.headAction}>
            <Button onClick={onCountAgain} disabled={busy || copy.phase === "running"}>
              <Icon name="retry" size="small" />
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
      <CheckTable rows={rows} copy={copy} site={site} onCount={onCount} />
      {open.folders.map((folder) => (
        <DifferenceRow
          key={folder.name}
          title={`${folder.name}: ${copyResult(folder, site).replace(/\.$/, "")}`}
          help={`${folder.turnedAway > 0 ? `${folder.message} ` : ""}Retry copies only what is missing, or accept the difference and go on.`}
          busy={busy}
          onAccept={() => onAcceptFolder(folder.name)}
        >
          <Button size="small" onClick={onRetry} disabled={busy || copy?.phase === "running"}>
            Retry the folder
          </Button>
        </DifferenceRow>
      ))}
      {open.rows.map((row) => (
        <DifferenceRow
          key={row.item}
          title={`${NAMES[row.item]}: ${difference(row, row.providerName ?? site)}`}
          help="Import the file again to retry, or accept the difference and go on. The check stays open until you choose."
          busy={busy}
          onAccept={() => onAccept(row.item)}
        >
          <Button size="small" onClick={() => onBack(row.item)}>Back to {NAMES[row.item]}</Button>
        </DifferenceRow>
      ))}
      <p className={styles.footnote}>
        {copy
          ? `Type the contact and calendar totals ${site} shows once you have imported those files.`
          : `Type the totals ${site} shows once its import has finished.`}
      </p>
    </div>
  );
}

/** How long typing pauses before a count is checked. */
const COUNT_PAUSE_MS = 600;

/** The table of counts: copied folders first, then each saved item. */
function CheckTable({
  rows,
  copy,
  site,
  onCount,
}: {
  rows: CheckRow[];
  copy: CopyView | null;
  site: string;
  onCount: (item: MoveItem, count: number | null) => void;
}) {
  const providers = new Set(rows.map((row) => row.providerName ?? site));
  const named = rows.find((row) => row.providerName)?.providerName ?? site;
  return (
    <table className={styles.table}>
      <thead>
        <tr>
          <th>What</th>
          <th>{copy ? "In the archive" : "Saved from Gmail"}</th>
          <th>In {providers.size > 1 ? "the new provider" : named}</th>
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
                    key={row.item}
                    label={`${NAMES[row.item]} count in ${row.providerName ?? site}`}
                    value={row.typed ?? null}
                    onCommit={(n) => onCount(row.item, n)}
                  />
                )}
              </td>
              <td>
                {row.result === "same" ? <Status state="done">Same.</Status> : result(row, row.providerName ?? site)}
              </td>
            </tr>
          );
        })}
      </tbody>
    </table>
  );
}

/** One difference to settle: what differs, the way to retry it, and Accept. */
function DifferenceRow({
  title,
  help,
  busy,
  onAccept,
  children,
}: {
  title: string;
  help: string;
  busy: boolean;
  onAccept: () => void;
  children: ReactNode;
}) {
  return (
    <Panel inner className={styles.diff}>
      <div className={styles.strong}>{title}</div>
      <p className={styles.quiet}>{help}</p>
      <div className={styles.row}>
        {children}
        <Button size="small" variant="primary" onClick={onAccept} disabled={busy}>
          Accept and continue
        </Button>
      </div>
    </Panel>
  );
}

/** How far the typed count is from the saved one, in words. */
function difference(row: CheckRow, site: string) {
  const diff = (row.typed ?? 0) - (row.saved ?? 0);
  return `${Math.abs(diff).toLocaleString()} ${diff < 0 ? "fewer" : "more"} in ${site}`;
}

/** The Result cell for one item. */
function result(row: CheckRow, site: string) {
  switch (row.result) {
    case "same":
      return "Same.";
    case "waiting":
      return "Type the count.";
    case "differs": {
      const text = `${difference(row, site)}.`;
      return row.accepted ? `${text} Accepted.` : text;
    }
    default:
      return row.skipped ? "Skipped." : "Not counted.";
  }
}

/** A count the user types, checked a moment after typing stops, or on leaving the field or Enter (E2E-034). */
function CountField({
  label,
  value,
  onCommit,
}: {
  label: string;
  value: number | null;
  onCommit: (n: number | null) => void;
}) {
  const [text, setText] = useState(value === null ? "" : String(value));
  const timer = useRef<number | undefined>(undefined);
  const field = useRef<HTMLInputElement>(null);
  useEffect(() => () => window.clearTimeout(timer.current), []);
  // A count saved elsewhere shows here, unless the user is typing in the field.
  useEffect(() => {
    if (document.activeElement !== field.current) setText(value === null ? "" : String(value));
  }, [value]);
  function commit(typed: string) {
    window.clearTimeout(timer.current);
    const cleaned = typed.replace(/[\s,.]/g, "");
    if (cleaned === "") {
      if (value !== null) onCommit(null);
      return;
    }
    if (!/^\d+$/.test(cleaned)) return;
    const n = Number(cleaned);
    if (n !== value) onCommit(n);
  }
  // The field stays usable while a count is saved, so typing keeps its focus.
  return (
    <TextField
      ref={field}
      className={styles.count}
      aria-label={label}
      inputMode="numeric"
      value={text}
      onChange={(event) => {
        const typed = event.target.value;
        setText(typed);
        window.clearTimeout(timer.current);
        timer.current = window.setTimeout(() => commit(typed), COUNT_PAUSE_MS);
      }}
      onBlur={() => commit(text)}
      onKeyDown={(event) => {
        if (event.key === "Enter") commit(text);
      }}
    />
  );
}
