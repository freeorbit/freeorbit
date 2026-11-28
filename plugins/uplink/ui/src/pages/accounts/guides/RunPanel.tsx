import type { RunView, RunRow } from "@freeorbit/plugin-client";
import { Button, Panel, Progress, Row, Status, type StatusState, WindowedRows } from "@freeorbit/ui-kit";
import type { ReactNode } from "react";

import { dollars } from "../../../text/format.ts";
import { finishedCount, guides, notReached, services } from "./guidesText.ts";
import text from "../accountsText.module.css";
import styles from "./Guides.module.css";

/** A service's state, as its row says it (GM-37.3). */
function serviceStatus(row: RunRow, check: boolean): { state: StatusState; text: string } {
  switch (row.state) {
    case "waiting":
      return { state: "waiting", text: "Waiting" };
    case "searching":
      return { state: "progress", text: "Searching" };
    case "done":
      return {
        state: "done",
        // A check that found nothing new means the guide still matches (GM-39.4).
        text: row.found ? `${check ? "New steps" : "Found"} · ${row.found}` : check ? "Still matches" : "Found",
      };
    case "left-out":
      return { state: "skipped", text: `Left out · ${row.reason ?? ""}` };
    case "failed":
      return { state: "failed", text: row.reason ?? "Failed" };
  }
}

/**
 * A run's services, up to 600, in one frame with its head and foot strips
 * (D-DS-146): only the rows in view are built (PERF-WINDOW).
 */
function RunRows({
  rows,
  check,
  head,
  headTitle = false,
  foot,
}: {
  rows: RunRow[];
  check: boolean;
  head: ReactNode;
  headTitle?: boolean;
  foot?: ReactNode;
}) {
  return (
    <WindowedRows
      className={styles.runList}
      bodyClassName={styles.scroll}
      head={head}
      headTitle={headTitle}
      foot={foot}
      items={rows}
      rowKey={(row) => row.organization}
      estimate={36}
      renderRow={(row) => {
        const status = serviceStatus(row, check);
        return (
          <Row
            trail={
              <>
                <Status state={status.state}>{status.text}</Status>
                <span className={styles.cost}>
                  {row.state === "searching" ? "…" : row.costCents > 0 ? dollars(row.costCents) : ""}
                </span>
              </>
            }
          >
            <span className={text.strong}>{row.name}</span> <span className={text.muted}>{row.category}</span>
          </Row>
        );
      }}
    />
  );
}

// gm-guides-run. A run as it goes: progress, spend against the cap, Stop, and
// each service's state (GM-37.3). It goes on if the user leaves the tab.
export function RunPanel({ run, busy, onStop }: { run: RunView; busy: boolean; onStop: () => void }) {
  const done = finishedCount(run);
  const waiting = notReached(run);
  return (
    <div className={styles.listPanel}>
      <p className={text.secondary}>
        You can leave this tab. The run goes on, and the status bar shows it. Stop finishes what is in progress and
        keeps every guide found.
      </p>
      <RunRows
        rows={run.services.filter((row) => row.state !== "waiting")}
        check={run.kind === "check"}
        headTitle
        head={
          <>
            <span className={text.strong}>
              {run.kind === "check" ? "Checking guides" : "Fetching guides"} · {done} of {run.services.length} done
            </span>
            <Progress className={styles.runBar} label="Services done" value={done} max={Math.max(run.services.length, 1)} />
            <span className={text.secondary}>
              Spent {dollars(run.spentCents)} of {dollars(run.capCents)}
            </span>
            <Button disabled={busy} onClick={onStop} className={styles.push}>
              Stop
            </Button>
          </>
        }
        foot={waiting > 0 ? `${waiting} more waiting` : undefined}
      />
    </div>
  );
}

// gm-guides-done, gm-guides-cap, gm-guides-refused. How a run ended, what it
// found and spent, and what was left out with each reason (GM-37.6 to
// GM-37.8, GM-37.13, GM-37.19).
export function RunSummary({
  run,
  newGuides,
  onReview,
  onSettings,
  onBack,
}: {
  run: RunView;
  /** Guides this run found that wait in Review: for a check, those whose steps changed (UI-014). */
  newGuides: number;
  onReview: () => void;
  onSettings: () => void;
  onBack: () => void;
}) {
  const found = run.services.filter((row) => row.state === "done").length;
  // A service failed by the account refusal says only what the run says above it (gm-guides-refused).
  const out = run.services.filter(
    (row) => row.state === "left-out" || (row.state === "failed" && !(run.state === "refused" && row.reason === run.said)),
  );
  const left = notReached(run);
  const head: { state: StatusState; text: string } =
    run.state === "refused"
      ? { state: "failed", text: "Run stopped" }
      : run.state === "at-cap"
        ? { state: "waiting", text: "Stopped at the cap" }
        : run.state === "stopped"
          ? { state: "waiting", text: "Run stopped" }
          : { state: "done", text: run.kind === "check" ? "Check finished" : "Run finished" };
  return (
    <>
      <Panel className={styles.panel}>
        <div className={styles.runHead}>
          <Status state={head.state}>{head.text}</Status>
          <span className={text.secondary}>
            {run.kind === "check" ? `${services(found)} checked` : `${guides(newGuides)} found`}
            {out.length > 0 ? ` · ${out.length} left out` : ""} · spent {dollars(run.spentCents)} of{" "}
            {dollars(run.capCents)}
          </span>
        </div>
        {run.state === "refused" && run.said && (
          <p className={styles.danger} role="alert">
            {run.said}
          </p>
        )}
        <p className={text.secondary}>
          {run.state === "refused"
            ? `Nothing more started. The ${left} not reached stay ticked in Find new. Check your Claude account, then fetch again.`
            : run.state === "at-cap"
              ? `The next service could have passed your cap, so nothing more started. The ${left} not reached stay ticked in Find new, for a run with a higher cap.`
              : run.state === "stopped"
                ? `Nothing more started. ${run.said ?? `The ${left} not reached stay ticked in Find new.`}`
                : run.kind === "check"
                  ? "A guide that still matches has its new checked date. New steps are on their services, marked Not checked yet, and in Review."
                  : "Each guide is already on its service in the checklist, marked Not checked yet. Check them now, or when you get to each service."}
        </p>
        <div className={styles.buttons}>
          {newGuides > 0 && (
            <Button variant="primary" onClick={onReview}>
              Review {guides(newGuides)}
            </Button>
          )}
          {run.state === "refused" && <Button onClick={onSettings}>Open Settings</Button>}
          <Button onClick={onBack}>Back to the list</Button>
        </div>
      </Panel>
      {out.length > 0 && (
        <RunRows
          rows={out}
          check={run.kind === "check"}
          head="Left out, with the reason"
          foot="These stay in Find new, unticked. Nothing is retried on its own. The Claude console holds your true bill."
        />
      )}
    </>
  );
}
