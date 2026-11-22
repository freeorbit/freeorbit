import type { ReactNode } from "react";

import {
  openPart,
  openWebAddress,
  percent,
  type Choice,
  type ItemState,
  type ItemStatus,
  type MoveItem,
} from "@freeorbit/plugin-client";
import { Button, Checkbox, counted, grouped, Icon, Pill, type StatusState, StepNumber, Tooltip } from "@freeorbit/ui-kit";

import { savedWhere } from "../../text/format.ts";
import { PLUGIN } from "../../plugin.ts";

import { StepHelp } from "../../parts/StepHelp.tsx";
import { NAMES } from "./moveNotes.ts";
import styles from "./MoveSteps.module.css";

const PILL: Record<ItemState, string> = {
  "not-started": "Not started",
  saving: "Saving",
  paused: "Paused",
  failed: "Failed",
  saved: "Waiting on you",
  imported: "Done",
  skipped: "Skipped",
};

const TONE: Record<ItemState, StatusState> = {
  "not-started": "none",
  saving: "progress",
  paused: "waiting",
  failed: "failed",
  saved: "waiting",
  imported: "done",
  skipped: "skipped",
};

/** One saved-file item (mail, contacts, or calendar): save the file, open the import, then say it is done. */
export function MoveItemStep(props: {
  item: MoveItem;
  status: ItemStatus;
  savedTo: string | null;
  site: string;
  busy: boolean;
  helpTitle: string;
  help: string;
  note?: string | null;
  lead?: string;
  choices?: ReactNode;
  canSkip?: boolean;
  saveLine: string;
  /** Said when the saved file no longer matches what is chosen (GM-07). */
  outOfDate?: string | null;
  saveLabel: string;
  canSave: boolean;
  openLine: string;
  openLabel: string;
  openUrl: string;
  doneLine: string;
  doneLabel: string;
  footnote?: string;
  onSave: () => void;
  onMark: (state: ItemState) => void;
  onResume?: () => void;
}) {
  const { status } = props;
  const state = status.state;
  const hasFile = state === "saved" || state === "imported";
  const stale = hasFile && Boolean(props.outOfDate);
  const saving = state === "saving";
  if (state === "skipped") {
    return <SkippedItem item={props.item} busy={props.busy} onMoveAnyway={() => props.onMark("not-started")} />;
  }
  return (
    <div className={styles.pane}>
      <div className={styles.head}>
        <h2 className={styles.title}>{NAMES[props.item]}</h2>
        <Pill tone={TONE[state]}>{PILL[state]}</Pill>
        {props.canSkip && state !== "imported" && !saving && (
          <span className={styles.headAction}>
            <Button variant="plain" size="small" onClick={() => props.onMark("skipped")} disabled={props.busy}>
              Skip {props.item === "contacts" ? "contacts" : "calendars"}
            </Button>
          </span>
        )}
      </div>
      <StepHelp stepId={`move.${props.item}`} title={props.helpTitle}>
        {props.help}
      </StepHelp>
      {props.note && <p className={styles.note}>{props.note}</p>}
      {props.lead && <p className={styles.lead}>{props.lead}</p>}
      {props.choices}
      <ol className={styles.steps}>
        <NumberedStep number={1} line={props.saveLine}>
          {saving && (
            <p className={styles.quiet} role="status">
              {status.total > 0 ? `Saving… ${percent(status.done, status.total)}` : "Saving…"}
            </p>
          )}
          {state === "paused" && <p className={styles.quiet}>Saving paused. Resume carries on where it stopped.</p>}
          {state === "failed" && (
            <p className={styles.refusedLine} role="alert">
              <span className={styles.mark} aria-hidden="true">
                !
              </span>
              {status.message || "The file could not be saved."} Save it again to retry.
            </p>
          )}
          {hasFile && (
            <p className={styles.done}>
              Saved {props.savedTo ? where(props.savedTo, props.item) : "the file"}.{" "}
              {savedCount(props.item, status.saved)}.
            </p>
          )}
          {stale && (
            <p className={styles.refusedLine} role="alert">
              <span className={styles.mark} aria-hidden="true">
                !
              </span>
              {props.outOfDate}
            </p>
          )}
          <div className={styles.row}>
            {state === "paused" && props.onResume ? (
              <Button variant="primary" onClick={props.onResume} disabled={props.busy}>
                Resume
              </Button>
            ) : (
              <Button size="small"
                variant={hasFile && !stale ? "quiet" : "primary"}
                onClick={props.onSave}
                disabled={props.busy || saving || !props.canSave}
              >
                {hasFile ? "Save again" : props.saveLabel}
              </Button>
            )}
          </div>
        </NumberedStep>
        <NumberedStep number={2} line={props.openLine}>
          <Tooltip text={props.openUrl}>
            <Button size="small" onClick={() => void openWebAddress(props.openUrl)}>
              {props.openLabel}
              <Icon name="external" size="small" />
            </Button>
          </Tooltip>
        </NumberedStep>
        <NumberedStep number={3} line={props.doneLine}>
          <div className={styles.row}>
            {state === "imported" ? (
              <span className={styles.done}>
                {props.status.copied
                  ? `Done. Copied to ${props.status.importedInto} before you changed provider.`
                  : `Done. You said the import into ${props.status.importedInto ?? props.site} finished.`}
              </span>
            ) : (
              <Button
                size="small"
                variant={state === "saved" ? "primary" : "quiet"}
                onClick={() => props.onMark("imported")}
                disabled={props.busy || state !== "saved"}
              >
                {props.doneLabel}
              </Button>
            )}
          </div>
        </NumberedStep>
      </ol>
      {props.footnote && <p className={styles.footnote}>{props.footnote}</p>}
    </div>
  );
}

/** An item the user skipped, with the way back. */
function SkippedItem({ item, busy, onMoveAnyway }: { item: MoveItem; busy: boolean; onMoveAnyway: () => void }) {
  return (
    <div className={styles.pane}>
      <div className={styles.head}>
        <h2 className={styles.title}>{NAMES[item]}</h2>
        <Pill tone="skipped">Skipped</Pill>
      </div>
      <p className={styles.intro}>
        You skipped {item === "calendar" ? "calendars" : NAMES[item].toLowerCase()}. The journey goes on without them,
        and Gmail keeps its copy.
      </p>
      <Button onClick={onMoveAnyway} disabled={busy}>
        Move them after all
      </Button>
    </div>
  );
}

/** One numbered step: its badge, its line, and what the step holds. */
function NumberedStep({ number, line, children }: { number: number; line: string; children: ReactNode }) {
  return (
    <li className={styles.step}>
      <StepNumber>{number}</StepNumber>
      <div className={styles.body}>
        <p className={styles.line}>{line}</p>
        {children}
      </div>
    </li>
  );
}

/** Where the file went, by name and folder. */
function where(path: string, item: MoveItem) {
  if (item === "calendar") return `the files in ${path}`;
  return savedWhere(path);
}

/** The count of what a saved file holds. */
export function savedCount(item: MoveItem, n: number) {
  if (item === "mail") return counted(n, "message", "messages");
  if (item === "contacts") return counted(n, "contact", "contacts");
  return counted(n, "event", "events");
}

/** The folders or calendars in the archive, each ticked in or left out. */
export function Choices({
  label,
  head,
  rows,
  unit,
  busy,
  onToggle,
  footnote,
}: {
  label: string;
  head: [string, string, string];
  rows: Choice[];
  unit: string;
  busy: boolean;
  onToggle: (row: Choice) => void;
  footnote?: string;
}) {
  return (
    <>
      <div className={styles.label}>{label}</div>
      <div className={styles.choices}>
        <div className={`${styles.choice} ${styles.choiceHead}`}>
          <span />
          <span>{head[0]}</span>
          <span>{head[1]}</span>
          <span>{head[2]}</span>
        </div>
        {rows.map((row) => (
          <label key={row.name} className={row.included ? styles.choice : `${styles.choice} ${styles.off}`}>
            <Checkbox checked={row.included} disabled={busy} onChange={() => onToggle(row)} />
            <span className={styles.choiceName}>{row.name}</span>
            <span>
              {grouped(row.count)}
              {unit}
            </span>
            <span>{row.included ? "Included" : "Left out"}</span>
          </label>
        ))}
      </div>
      {footnote && <p className={styles.quiet}>{footnote}</p>}
    </>
  );
}

/**
 * gm-move-imap-contacts (GM-26). Mail comes from Gmail over IMAP, which
 * carries no contacts or calendars, and no archive is brought in. The step
 * sends the user to Prepare for one, or lets them skip.
 */
export function NeedsArchive({
  item,
  site,
  busy,
  onSkip,
}: {
  item: MoveItem;
  site: string;
  busy: boolean;
  onSkip: () => void;
}) {
  const what = item === "calendar" ? "calendars" : NAMES[item].toLowerCase();
  const fileKind = item === "contacts" ? "one vCard file" : item === "calendar" ? "iCal files" : "one mail file";
  return (
    <div className={styles.pane}>
      <div className={styles.head}>
        <h2 className={styles.title}>{NAMES[item]}</h2>
        <Pill tone="none">Not started</Pill>
      </div>
      <StepHelp stepId={`move.${item}.imap`} title={`About ${what} with IMAP`}>
        {`Your mail comes from Gmail over IMAP, and IMAP carries mail only. ${item === "calendar" ? "Calendars" : NAMES[item]} are saved from a Takeout archive, as ${fileKind} you import at ${site}.`}
      </StepHelp>
      <p className={styles.intro}>
        To move your {what}, bring in a Takeout archive with {NAMES[item]} ticked. Your mail still comes from IMAP.
      </p>
      <div className={styles.row}>
        <Button variant="primary" onClick={() => openPart(PLUGIN, "prepare")}>
          Bring in a Takeout on Prepare
        </Button>
        {item !== "mail" && (
          <Button onClick={onSkip} disabled={busy}>
            Skip {what}
          </Button>
        )}
      </div>
      {item !== "mail" && (
        <p className={styles.quiet}>Skipping leaves your {what} in Google. You can come back and move them later.</p>
      )}
    </div>
  );
}
