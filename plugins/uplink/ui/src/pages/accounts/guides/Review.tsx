import { useEffect, useState } from "react";

import {
  commands,
  errorText,
  unwrap,
  type FoundReviewRow,
  type GuidePick,
  type GuideTab,
  type ServiceGuide,
} from "@freeorbit/plugin-client";
import { Button, Checkbox, ConfirmDialog, ErrorLine, Guide, GuideSources, ListGroup, Panel, Placeholder, Row, useShutGroups } from "@freeorbit/ui-kit";

import { shortDate } from "@freeorbit/ui-kit/format";

import { GuideEditor } from "../guide/GuideEditor.tsx";
import { replaceKeptLine } from "../guide/foundView.ts";
import { seededFromFound, useReplaceFound } from "../guide/useReplaceFound.tsx";
import { openLink } from "../guide/openLink.ts";
import { guides, plural } from "./guidesText.ts";
import styles from "./Guides.module.css";

const key = (row: { organization: string; task: string }) => `${row.organization}|${row.task}`;

/** The guides a discard names: up to three, then how many more. */
function named(rows: FoundReviewRow[]): string {
  const names = rows.slice(0, 3).map((row) => `${row.name}'s ${row.label}`);
  const more = rows.length - names.length;
  return more > 0 ? `${names.join(", ")}, and ${more} more,` : names.join(", ");
}

/** Review's rows by run, newest first, as GM-40.1 groups them. */
function byRun(rows: FoundReviewRow[]): { run: number; found: string; rows: FoundReviewRow[] }[] {
  const out: { run: number; found: string; rows: FoundReviewRow[] }[] = [];
  for (const row of rows) {
    const last = out[out.length - 1];
    if (last && last.run === row.run) last.rows.push(row);
    else out.push({ run: row.run, found: row.found, rows: [row] });
  }
  return out;
}

/** The found guide on a service's tab, as the editor and the detail take it. */
function foundTab(guide: ServiceGuide, task: string): GuideTab | undefined {
  return guide.tabs.find((tab) => tab.id === task);
}

/** One open row: the found guide beside ours, with sources (GM-40.2). */
function Detail({ row }: { row: FoundReviewRow }) {
  const [guide, setGuide] = useState<ServiceGuide | null>(null);
  const [error, setError] = useState<string | null>(null);
  useEffect(() => {
    let gone = false;
    unwrap(commands.uplinkServiceGuide(row.organization)).then(
      (next) => !gone && setGuide(next),
      (err: unknown) => !gone && setError(errorText(err)),
    );
    return () => {
      gone = true;
    };
  }, [row.organization]);
  const tab = guide ? foundTab(guide, row.task) : undefined;
  return (
    <Panel className={`${styles.detail} ${styles.reviewDetail}`}>
      <h3 className={styles.strong}>
        {row.name} · {row.label}
      </h3>
      <p className={styles.waiting}>Found by the assistant on {shortDate(row.found)}. Not checked yet.</p>
      {tab?.found && (
        <>
          <Guide
            sections={tab.found.sections}
            onOpenLink={openLink}
            footer={
              <GuideSources sources={tab.found.sources} checked={tab.found.found} dateLabel="Read" onOpen={openLink} />
            }
          />
        </>
      )}
      {tab && tab.ours === "covered" ? (
        <>
          <p className={styles.label}>Our guide</p>
          <Guide sections={tab.shipped} onOpenLink={openLink} />
        </>
      ) : (
        tab && <p className={styles.muted}>We ship no guide for this task, so there is nothing to compare it with.</p>
      )}
      <ErrorLine text={error} />
    </Panel>
  );
}

// gm-guides-edit. The ticked guides one after another in the guide editor;
// Save and next makes one the user's own (GM-40.4). Leaving with edits not
// saved asks first (GM-40.8, D-GM-125).
function BulkEdit({ picks, onDone }: { picks: FoundReviewRow[]; onDone: () => void }) {
  const [at, setAt] = useState(0);
  const [guide, setGuide] = useState<ServiceGuide | null>(null);
  const [leaving, setLeaving] = useState<null | (() => void)>(null);
  const [error, setError] = useState<string | null>(null);
  const row = picks[at];
  const tab = guide && row ? foundTab(guide, row.task) : undefined;
  const label = row ? (row.label) : "";
  const replace = useReplaceFound(row?.organization ?? "", row?.task ?? "change-email", !!tab?.own, tab ? replaceKeptLine(tab) : "", `${row?.name}, ${label}`);

  useEffect(() => {
    if (!row) return;
    let gone = false;
    setGuide(null);
    unwrap(commands.uplinkServiceGuide(row.organization)).then(
      (next) => !gone && setGuide(next),
      (err: unknown) => !gone && setError(errorText(err)),
    );
    return () => {
      gone = true;
    };
  }, [row]);

  if (!row) return null;
  const next = () => (at + 1 < picks.length ? setAt(at + 1) : onDone());
  // The found guide seeds the editor, as the user's own would.
  const seeded = tab ? seededFromFound(tab) : undefined;

  return (
    <Panel className={styles.listPanel}>
      <div className={styles.runHead}>
        <span className={styles.secondary}>
          Editing {at + 1} of {picks.length} ticked
        </span>
        <span className={styles.strong}>{row.name}</span>
        <span className={styles.muted}>{row.label}</span>
        <span className={`${styles.muted} ${styles.push}`}>Found by the assistant on {shortDate(row.found)}</span>
      </div>
      <p className={styles.secondary}>Saving makes it your own guide, with the found sources kept.</p>
      {seeded && (
        <GuideEditor
          key={key(row)}
          organization={row.organization}
          tab={seeded}
          start="sections"
          saveTo={replace.saveTo}
          footer={{
            start: (
              <Button disabled={at === 0} onClick={() => setLeaving(() => () => setAt(at - 1))}>
                Back
              </Button>
            ),
            note: "The guide stays on this computer.",
            cancel: "Stop editing",
            beforeSave: <Button onClick={next}>Skip</Button>,
            save: picks[at + 1]
              ? `Save and next: ${picks[at + 1]!.name}, ${picks[at + 1]!.label}`
              : "Save",
          }}
          onSaved={next}
          onCancel={() => setLeaving(() => onDone)}
        />
      )}
      <ErrorLine text={error} />
      {leaving && (
        <ConfirmDialog
          title="Leave this guide without saving?"
          tone="primary"
          confirmLabel="Stay"
          cancelLabel="Discard changes"
          onConfirm={() => setLeaving(null)}
          onCancel={() => {
            const go = leaving;
            setLeaving(null);
            go();
          }}
          onDismiss={() => setLeaving(null)}
        >
          <p>Your edits to this guide are not saved. Stay to save them, or discard them and go on.</p>
        </ConfirmDialog>
      )}
      {replace.dialog}
    </Panel>
  );
}

// gm-guides-review, gm-guides-discard. Found guides not checked yet, newest
// run first: tick, Mark checked, Edit, or Discard after asking (GM-40).
export function Review({
  rows,
  busy,
  onMarkChecked,
  onDiscard,
  onEdited,
}: {
  rows: FoundReviewRow[];
  busy: boolean;
  onMarkChecked: (picks: GuidePick[]) => void;
  onDiscard: (picks: GuidePick[]) => void;
  onEdited: () => void;
}) {
  const [ticks, setTicks] = useState<Set<string>>(new Set());
  const [open, setOpen] = useState<string | null>(null);
  const [asking, setAsking] = useState(false);
  const [editing, setEditing] = useState<FoundReviewRow[] | null>(null);
  const picked = rows.filter((row) => ticks.has(key(row)));
  const picks: GuidePick[] = picked.map((row) => ({
    organization: row.organization,
    task: row.task,
  }));
  // The first row opens until another is picked (gm-guides-review).
  const shown = rows.find((row) => key(row) === open) ?? rows[0] ?? null;
  const toggle = (list: FoundReviewRow[], on: boolean) =>
    setTicks((before) => {
      const after = new Set(before);
      for (const row of list) on ? after.add(key(row)) : after.delete(key(row));
      return after;
    });

  if (editing) {
    return (
      <BulkEdit
        picks={editing}
        onDone={() => {
          setEditing(null);
          setTicks(new Set());
          onEdited();
        }}
      />
    );
  }
  if (rows.length === 0) {
    return (
      <Placeholder state="empty" icon="checkCopy" title="Nothing to check">
        Every found guide is checked.
      </Placeholder>
    );
  }

  return (
    <div className={styles.review}>
      <ReviewList
        rows={rows}
        ticks={ticks}
        shown={shown ? key(shown) : null}
        ticked={picks.length}
        busy={busy}
        onToggle={toggle}
        onOpen={setOpen}
        onMarkChecked={() => onMarkChecked(picks)}
        onEdit={() => setEditing(picked)}
        onDiscard={() => setAsking(true)}
      />
      {shown && <Detail key={key(shown)} row={shown} />}
      {asking && (
        <DiscardDialog
          picked={picked}
          busy={busy}
          onConfirm={() => {
            setAsking(false);
            onDiscard(picks);
            setTicks(new Set());
          }}
          onCancel={() => setAsking(false)}
        />
      )}
    </div>
  );
}

/** Review's list, by run, with its ticks and the foot's actions (GM-40.1). */
function ReviewList({
  rows,
  ticks,
  shown,
  ticked,
  busy,
  onToggle,
  onOpen,
  onMarkChecked,
  onEdit,
  onDiscard,
}: {
  rows: FoundReviewRow[];
  ticks: Set<string>;
  /** The open row's key. */
  shown: string | null;
  ticked: number;
  busy: boolean;
  onToggle: (list: FoundReviewRow[], on: boolean) => void;
  onOpen: (rowKey: string) => void;
  onMarkChecked: () => void;
  onEdit: () => void;
  onDiscard: () => void;
}) {
  const [closed, toggleRun] = useShutGroups();
  return (
    <div className={`${styles.listPanel} ${styles.reviewList}`}>
      {/* One frame, a tinted head per run (D-DS-145). Up to 600 services' found
          guides: only the rows in view are built, and the open one is
          scrolled to (PERF-WINDOW, PERF-079). */}
      <ListGroup
        className={styles.groups}
        bodyClassName={styles.scroll}
        indent
        collapsed={closed}
        onToggleGroup={toggleRun}
        groups={byRun(rows).map((group) => ({
          id: String(group.run),
          label: `Run of ${shortDate(group.found)}`,
          head: (
            <Checkbox
              className={styles.groupTick}
              checked={group.rows.every((row) => ticks.has(key(row)))}
              onChange={(event) => onToggle(group.rows, event.target.checked)}
            >
              <span className={styles.strong}>
                Run of {shortDate(group.found)} · {guides(group.rows.length)}
              </span>
            </Checkbox>
          ),
          items: group.rows,
        }))}
        rowKey={key}
        estimate={52}
        reveal={shown ?? undefined}
        renderRow={(row) => (
          <Row
            open={shown === key(row)}
            trail={
              <Button variant="text" size="small" onClick={() => onOpen(key(row))}>
                Open
              </Button>
            }
          >
            <div className={styles.reviewCell}>
              <Checkbox checked={ticks.has(key(row))} onChange={(event) => onToggle([row], event.target.checked)}>
                <span className={styles.name}>{row.name}</span>
                <span className={styles.why}>
                  {row.label} · {plural(row.steps, "step")} · {plural(row.sources, "source")}
                </span>
              </Checkbox>
              {row.warning && <span className={styles.waiting}>{row.warning}</span>}
            </div>
          </Row>
        )}
      />
      <div className={styles.footBar}>
        <span className={styles.strong}>{ticked} ticked</span>
        <Button size="small" variant="primary" disabled={busy || ticked === 0} onClick={onMarkChecked}>
          Mark checked
        </Button>
        <Button size="small" disabled={busy || ticked === 0} onClick={onEdit}>
          {ticked > 0 ? `Edit ${ticked}` : "Edit"}
        </Button>
        <Button size="small" disabled={busy || ticked === 0} onClick={onDiscard}>
          Discard
        </Button>
      </div>
    </div>
  );
}

// gm-guides-discard. Asks before the ticked found guides go (GM-40).
function DiscardDialog({
  picked,
  busy,
  onConfirm,
  onCancel,
}: {
  picked: FoundReviewRow[];
  busy: boolean;
  onConfirm: () => void;
  onCancel: () => void;
}) {
  return (
    <ConfirmDialog
      title={`Discard ${guides(picked.length)}?`}
      confirmLabel={`Discard ${guides(picked.length)}`}
      busy={busy}
      onConfirm={onConfirm}
      onCancel={onCancel}
    >
      <p>{named(picked)} leave Review and their services. Our guides and your own stay as they are.</p>
      <p className={styles.muted}>This cannot be undone. A new run can fetch them again, at its cost.</p>
    </ConfirmDialog>
  );
}
