import type { FoundService, ScanStatus } from "@freeorbit/plugin-client";
import {
  openPart,
  percent,
} from "@freeorbit/plugin-client";
import { Button, ErrorLine, Icon, Panel, Pill, Placeholder, Progress, Row, Status, useScrollFade, WindowedRows } from "@freeorbit/ui-kit";
import { counted, grouped } from "@freeorbit/ui-kit/format";

import { PLUGIN } from "../../plugin.ts";
import { subtitle } from "../../text/format.ts";
import { StepHelp } from "../../parts/StepHelp.tsx";
import styles from "./ScanTab.module.css";

const SCAN_HELP =
  "Reads who wrote, who you wrote to, and the subject. Mail you deleted cannot be found. You can add a service by name. It does not send mail or change Gmail.";

/** The Scan tab on Accounts: start, pause, or resume the header scan, and the services found so far. */
export function ScanTab({
  status,
  fromGmail,
  busy,
  onStart,
  onPause,
  onResume,
  onOpenChecklist,
}: {
  /** Known before the tab draws: with no status, Accounts draws loading or the failed read instead (UI-032). */
  status: ScanStatus;
  /** Mail came from Gmail over IMAP, so there is no Takeout to name (GM-26). */
  fromGmail: boolean;
  busy: boolean;
  onStart: () => void;
  onPause: () => void;
  onResume: () => void;
  onOpenChecklist: () => void;
}) {
  const phase = status.phase;
  const services = status.services;
  const needs = fromGmail ? "The scan reads your mail once Prepare has read it." : "The scan reads a Takeout archive you have already brought in.";
  const toPrepare = (
    <Button variant="primary" onClick={() => openPart(PLUGIN, "prepare")}>
      {fromGmail ? "Go to Prepare" : "Bring in a Takeout"}
    </Button>
  );
  return (
    <>
      <StepHelp stepId="accounts.scan" title="About the scan">
        {SCAN_HELP}
      </StepHelp>
      {phase === "need-archive" && services.length === 0 && (
        <Placeholder state="empty" icon="archive" title="Nothing to scan yet" action={toPrepare}>
          {needs}
        </Placeholder>
      )}
      {/* A service added by name lists below, and a Placeholder never sits beside rows (D-DS-100, UI-028). */}
      {phase === "need-archive" && services.length > 0 && (
        <Panel inner className={styles.panel}>
          <p>{needs}</p>
          {toPrepare}
        </Panel>
      )}
      {phase === "idle" && (
        <Panel inner className={styles.panel}>
          <p>This reads headers only. It does not send mail or change Gmail.</p>
          <Button variant="primary" onClick={onStart} disabled={busy}>
            Start the scan
          </Button>
        </Panel>
      )}
      {(phase === "running" || phase === "paused" || phase === "failed") && (
        <Panel inner className={styles.panel}>
          <div className={styles.progressHead}>
            <div>
              <div className={styles.progressTitle}>
                {phase === "paused"
                  ? "Scan paused"
                  : phase === "failed"
                    ? "Scan stopped"
                    : fromGmail
                      ? "Scanning your mail"
                      : "Scanning your Takeout"}
                {phase === "running" && <Status state="progress">In progress</Status>}
              </div>
              {/* The bar and what is read so far, as gm-accounts-scan draws them. */}
              <Progress className={styles.bar} label={percent(status.done, status.total)} value={status.done} max={status.total} />
              <div className={styles.progressMeta}>
                {status.total > 0
                  ? `${grouped(status.done)} of ${grouped(status.total)} messages read · ${counted(services.length, "service", "services")} found so far`
                  : "Starting"}
              </div>
            </div>
            {phase === "running" && (
              <Button onClick={onPause} disabled={busy}>
                <Icon name="pause" size="small" />
                Pause
              </Button>
            )}
            {phase === "paused" && (
              <Button variant="primary" onClick={onResume} disabled={busy}>
                Resume
              </Button>
            )}
            {phase === "failed" && (
              <Button variant="primary" onClick={onStart} disabled={busy}>
                Try again
              </Button>
            )}
          </div>
          {phase === "failed" && <ErrorLine text={status.message} />}
        </Panel>
      )}
      {services.length > 0 && (
        <section className={styles.found}>
          <ServiceList rows={services} label={phase === "done" ? "Found, newest first" : "Found so far, newest first"} />
          <div className={styles.footer}>
            <p>{phase === "done" ? "The scan is finished. Every service it found is on the checklist." : "The checklist fills in as the scan goes. You can work on it now."}</p>
            <Button onClick={onOpenChecklist}>Open checklist</Button>
          </div>
        </section>
      )}
      {phase === "done" && services.length === 0 && (
        <Placeholder state="empty" icon="search" title="No services showed up in the headers">
          Mail you deleted cannot be found. You can add a service by name.
        </Placeholder>
      )}
    </>
  );
}

/**
 * The services found, each with its counts and category. Only the rows in
 * view are built, so 600 services and a scan's progress cost a screenful
 * (PERF-074, PERF-WINDOW).
 */
function ServiceList({ rows, label }: { rows: FoundService[]; label: string }) {
  const fade = useScrollFade<HTMLElement>();
  return (
    <WindowedRows
      className={styles.list}
      bodyClassName={styles.scroll}
      head={label}
      role="list"
      aria-label={label}
      listRef={fade}
      items={rows}
      rowKey={(row) => row.organization}
      estimate={46}
      renderRow={(row) => (
        <Row role="listitem" trail={<Pill tone="neutral">{row.category}</Pill>}>
          <div className={styles.name}>{row.name}</div>
          <div className={styles.sub}>{subtitle(row)}</div>
        </Row>
      )}
    />
  );
}
