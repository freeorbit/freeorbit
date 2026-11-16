import type { RunView, RunRow } from "@freeorbit/plugin-client";
import { Button, Progress, Status, type StatusState, Panel } from "@freeorbit/ui-kit";

import { dollars, finishedCount, guides, notReached } from "./guidesText.ts";
import styles from "./Guides.module.css";

/** A service's state, as its row says it (GM-37.3). */
function serviceStatus(row: RunRow): { state: StatusState; text: string } {
  switch (row.state) {
    case "waiting":
      return { state: "waiting", text: "Waiting" };
    case "searching":
      return { state: "progress", text: "Searching" };
    case "done":
      return {
        state: "done",
        text: row.found ? `Found · ${row.found}` : "Found",
      };
    case "left-out":
      return { state: "skipped", text: `Left out · ${row.reason ?? ""}` };
    case "failed":
      return { state: "failed", text: row.reason ?? "Failed" };
  }
}

function Rows({ rows }: { rows: RunRow[] }) {
  return (
    <div className={styles.runRows}>
      {rows.map((row) => {
        const status = serviceStatus(row);
        return (
          <div key={row.organization} className={styles.runRow}>
            <span>
              <span className={styles.strong}>{row.name}</span> <span className={styles.muted}>{row.category}</span>
            </span>
            <Status state={status.state}>{status.text}</Status>
            <span className={styles.cost}>
              {row.state === "searching" ? "…" : row.costCents > 0 ? dollars(row.costCents) : ""}
            </span>
          </div>
        );
      })}
    </div>
  );
}

// gm-guides-run. A run as it goes: progress, spend against the cap, Stop, and
// each service's state (GM-37.3). It goes on if the user leaves the tab.
export function RunPanel({ run, busy, onStop }: { run: RunView; busy: boolean; onStop: () => void }) {
  const done = finishedCount(run);
  return (
    <Panel className={styles.listPanel}>
      <div className={styles.runHead}>
        <span className={styles.strong}>
          Fetching guides · {done} of {run.services.length} done
        </span>
        <Progress className={styles.runBar} label="Services done" value={done} max={Math.max(run.services.length, 1)} />
        <span className={styles.secondary}>
          Spent {dollars(run.spentCents)} of {dollars(run.capCents)}
        </span>
        <Button disabled={busy} onClick={onStop} className={styles.push}>
          Stop
        </Button>
      </div>
      <p className={styles.secondary}>
        You can leave this tab. The run goes on, and the status bar shows it. Stop finishes what is in progress and
        keeps every guide found.
      </p>
      <div className={styles.scroll}>
        <Rows rows={run.services.filter((row) => row.state !== "waiting")} />
      </div>
      {notReached(run) > 0 && <p className={styles.muted}>{notReached(run)} more waiting</p>}
    </Panel>
  );
}

// gm-guides-done, gm-guides-cap, gm-guides-refused. How a run ended, what it
// found and spent, and what was left out with each reason (GM-37.6 to
// GM-37.8, GM-37.13, GM-37.19).
export function RunSummary({
  run,
  onReview,
  onSettings,
  onBack,
}: {
  run: RunView;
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
          : { state: "done", text: "Run finished" };
  return (
    <>
      <Panel className={styles.panel}>
        <div className={styles.runHead}>
          <Status state={head.state}>{head.text}</Status>
          <span className={styles.secondary}>
            {guides(found)} found
            {out.length > 0 ? ` · ${out.length} left out` : ""} · spent {dollars(run.spentCents)} of{" "}
            {dollars(run.capCents)}
          </span>
        </div>
        {run.state === "refused" && run.said && (
          <p className={styles.danger} role="alert">
            {run.said}
          </p>
        )}
        <p className={styles.secondary}>
          {run.state === "refused"
            ? `Nothing more started. The ${left} not reached stay ticked in Find new. Check your Claude account, then fetch again.`
            : run.state === "at-cap"
              ? `The next service could have passed your cap, so nothing more started. The ${left} not reached stay ticked in Find new, for a run with a higher cap.`
              : run.state === "stopped"
                ? `Nothing more started. ${run.said ?? `The ${left} not reached stay ticked in Find new.`}`
                : "Each guide is already on its service in the checklist, marked Not checked yet. Check them now, or when you get to each service."}
        </p>
        <div className={styles.buttons}>
          {found > 0 && (
            <Button variant="primary" onClick={onReview}>
              Review {guides(found)}
            </Button>
          )}
          {run.state === "refused" && <Button onClick={onSettings}>Open Settings</Button>}
          <Button onClick={onBack}>Back to the list</Button>
        </div>
      </Panel>
      {out.length > 0 && (
        <>
          <p className={styles.label}>Left out, with the reason</p>
          <Panel className={styles.panel}>
            <Rows rows={out} />
          </Panel>
          <p className={styles.muted}>
            These stay in Find new, unticked. Nothing is retried on its own. The Claude console holds your true bill.
          </p>
        </>
      )}
    </>
  );
}
