import { memo, useEffect, useMemo, useState } from "react";

import {
  commands,
  errorText,
  unwrap,
  type FoundReviewRow,
  type GuidePick,
  type GuideTab,
  type ServiceGuide,
} from "@freeorbit/plugin-client";
import { Button, Checkbox, ConfirmDialog, ErrorLine, Guide, GuideSources, GuideTabs, ListGroup, Panel, Placeholder, Row, runsBy, SectionLabel, useShutGroups, useStableCallback } from "@freeorbit/ui-kit";

import { shortDate } from "@freeorbit/ui-kit/format";

import { GuideEditor } from "../guide/GuideEditor.tsx";
import { replaceKeptLine } from "../guide/foundView.ts";
import { seededFromFound, useReplaceFound } from "../guide/useReplaceFound.tsx";
import { openLink } from "../guide/openLink.ts";
import { guides, services } from "./guidesText.ts";
import { serviceLine, type ReviewService } from "./reviewRows.ts";
import text from "../accountsText.module.css";
import styles from "./Guides.module.css";

const key = (row: { organization: string; task: string }) => `${row.organization}|${row.task}`;

/** The guides a discard names: up to three, then how many more. */
function named(rows: FoundReviewRow[]): string {
  const names = rows.slice(0, 3).map((row) => `${row.name}'s ${row.label}`);
  const more = rows.length - names.length;
  return more > 0 ? `${names.join(", ")}, and ${more} more,` : names.join(", ");
}

/** The found guide on a service's tab, as the editor and the detail take it. */
function foundTab(guide: ServiceGuide, task: string): GuideTab | undefined {
  return guide.tabs.find((tab) => tab.id === task);
}

/** One open service: a tab for each task found, each the found guide beside ours, with sources (GM-40.2). */
function Detail({ service }: { service: ReviewService }) {
  const [guide, setGuide] = useState<ServiceGuide | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [task, setTask] = useState(service.guides[0]!.task);
  useEffect(() => {
    let gone = false;
    unwrap(commands.uplinkServiceGuide(service.organization)).then(
      (next) => !gone && setGuide(next),
      (err: unknown) => !gone && setError(errorText(err)),
    );
    return () => {
      gone = true;
    };
  }, [service.organization]);
  const row = service.guides.find((g) => g.task === task) ?? service.guides[0]!;
  const tab = guide ? foundTab(guide, row.task) : undefined;
  return (
    <Panel className={`${styles.detail} ${styles.reviewDetail}`}>
      <h3 className={text.strong}>{service.name}</h3>
      <GuideTabs tabs={service.guides.map((g) => ({ id: g.task, label: g.label }))} active={row.task} onSelect={setTask}>
        <ReviewTab row={row} tab={tab} />
      </GuideTabs>
      <ErrorLine text={error} />
    </Panel>
  );
}

/** One found guide on its tab, beside ours (GM-40.2). */
function ReviewTab({ row, tab }: { row: FoundReviewRow; tab: GuideTab | undefined }) {
  return (
    <div className={styles.reviewTab}>
      <p className={styles.waiting}>Found by the assistant on {shortDate(row.found)}. Not checked yet.</p>
      {row.warning && <p className={text.muted}>{row.warning}.</p>}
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
          <SectionLabel className={text.label}>Our guide</SectionLabel>
          <Guide sections={tab.shipped} onOpenLink={openLink} />
        </>
      ) : (
        tab && <p className={text.muted}>We ship no guide for this task, so there is nothing to compare it with.</p>
      )}
    </div>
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
        <span className={text.secondary}>
          Editing {at + 1} of {picks.length} ticked
        </span>
        <span className={text.strong}>{row.name}</span>
        <span className={text.muted}>{row.label}</span>
        <span className={`${text.muted} ${styles.push}`}>Found by the assistant on {shortDate(row.found)}</span>
      </div>
      <p className={text.secondary}>Saving makes it your own guide, with the found sources kept.</p>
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
  services: listed,
  busy,
  onMarkChecked,
  onDiscard,
  onEdited,
}: {
  services: ReviewService[];
  busy: boolean;
  onMarkChecked: (picks: GuidePick[]) => void;
  onDiscard: (picks: GuidePick[]) => void;
  onEdited: () => void;
}) {
  const [ticks, setTicks] = useState<Set<string>>(new Set());
  const [open, setOpen] = useState<string | null>(null);
  const [asking, setAsking] = useState(false);
  const [editing, setEditing] = useState<FoundReviewRow[] | null>(null);
  // A tick takes every found guide of its service (GM-40.3).
  const picked = listed.filter((s) => ticks.has(s.organization)).flatMap((s) => s.guides);
  const picks: GuidePick[] = picked.map((row) => ({
    organization: row.organization,
    task: row.task,
  }));
  // The first row opens until another is picked (gm-guides-review).
  const shown = listed.find((s) => s.organization === open) ?? listed[0] ?? null;
  const toggle = (list: ReviewService[], on: boolean) =>
    setTicks((before) => {
      const after = new Set(before);
      for (const s of list) on ? after.add(s.organization) : after.delete(s.organization);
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
  if (listed.length === 0) {
    return (
      <Placeholder state="empty" icon="checkCopy" title="Nothing to check">
        Every found guide is checked.
      </Placeholder>
    );
  }

  return (
    <div className={styles.review}>
      <ReviewList
        rows={listed}
        ticks={ticks}
        shown={shown?.organization ?? null}
        ticked={ticks.size}
        busy={busy}
        onToggle={toggle}
        onOpen={setOpen}
        onMarkChecked={() => onMarkChecked(picks)}
        onEdit={() => setEditing(picked)}
        onDiscard={() => setAsking(true)}
      />
      {shown && <Detail key={shown.organization} service={shown} />}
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
  rows: ReviewService[];
  ticks: Set<string>;
  /** The open service. */
  shown: string | null;
  /** How many services are ticked. */
  ticked: number;
  busy: boolean;
  onToggle: (list: ReviewService[], on: boolean) => void;
  onOpen: (rowKey: string) => void;
  onMarkChecked: () => void;
  onEdit: () => void;
  onDiscard: () => void;
}) {
  const [closed, toggleRun] = useShutGroups();
  // Grouped once a list, and each row drawn again only when it changes: a tick
  // redraws its own row, not all 600 (PERF-068).
  const runs = useMemo(() => runsBy(rows, (row) => String(row.run), (row) => `Run of ${shortDate(row.found)}`), [rows]);
  const toggle = useStableCallback(onToggle);
  const openRow = useStableCallback(onOpen);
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
        // Review's services by run, newest first, as GM-40.1 groups them.
        groups={runs.map((group) => ({
          id: group.id,
          label: group.label,
          head: (
            <Checkbox
              className={styles.groupTick}
              checked={group.rows.every((row) => ticks.has(row.organization))}
              onChange={(event) => onToggle(group.rows, event.target.checked)}
            >
              <span className={text.strong}>
                {group.label} · {services(group.rows.length)}
              </span>
            </Checkbox>
          ),
          items: group.rows,
        }))}
        rowKey={(row) => row.organization}
        estimate={52}
        reveal={shown ?? undefined}
        renderRow={(row) => (
          <ServiceItem
            row={row}
            open={shown === row.organization}
            ticked={ticks.has(row.organization)}
            onToggle={toggle}
            onOpen={openRow}
          />
        )}
      />
      <div className={styles.footBar}>
        <span className={text.strong}>{ticked} ticked</span>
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

// gm-guides-review. One service: clicking the row opens it, and only the box
// ticks (D-GM-224).
const ServiceItem = memo(function ServiceItem({
  row,
  open,
  ticked,
  onToggle,
  onOpen: openRow,
}: {
  row: ReviewService;
  open: boolean;
  ticked: boolean;
  onToggle: (list: ReviewService[], on: boolean) => void;
  onOpen: (rowKey: string) => void;
}) {
  const onTick = (on: boolean) => onToggle([row], on);
  const onOpen = () => openRow(row.organization);
  const { tasks, warnings } = serviceLine(row);
  return (
    // The name is the row's button and the box its sibling, so neither sits
    // inside the other; a click elsewhere on the row still opens it (UI-040).
    <Row open={open} className={styles.openRow} onClick={onOpen}>
      <div className={styles.reviewCell}>
        <span className={styles.reviewTick}>
          <Checkbox
            aria-label={`Tick ${row.name}`}
            checked={ticked}
            onClick={(event) => event.stopPropagation()}
            onChange={(event) => onTick(event.target.checked)}
          />
          <Button
            variant="bare"
            aria-pressed={open}
            onClick={(event) => {
              event.stopPropagation();
              onOpen();
            }}
          >
            <span className={styles.name}>{row.name}</span>
          </Button>
          <span className={styles.why}>{tasks}</span>
        </span>
        {warnings.map((warning) => (
          <span key={warning} className={styles.waiting}>
            {warning}
          </span>
        ))}
      </div>
    </Row>
  );
});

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
      <p className={text.muted}>This cannot be undone. A new run can fetch them again, at its cost.</p>
    </ConfirmDialog>
  );
}
