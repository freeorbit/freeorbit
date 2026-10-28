import { useEffect, useState } from "react";

import { commands, unwrap, type FoundService, type ScanStatus } from "@dealphabet/plugin-client";
import { Button, PageHeader, Pill } from "@dealphabet/ui-kit";

import { counted, percent } from "../format.ts";
import { StepHelp } from "../StepHelp.tsx";
import styles from "./Accounts.module.css";

const PLUGIN = "degoogle-gmail";

type Tab = "checklist" | "scan" | "contacts";

const HELP =
  "Reads who wrote, who you wrote to, and the subject. Mail you deleted cannot be found. You can add a service by name. It does not send mail or change Gmail.";

function openPrepare() {
  window.location.hash = `/plugins/${PLUGIN}/prepare`;
}

function years(row: FoundService): string {
  const start = row.earliest?.slice(0, 4);
  const end = row.latest?.slice(0, 4);
  if (!start && !end) return "";
  if (!start || !end || start === end) return start || end || "";
  return `${start}–${end}`;
}

function subtitle(row: FoundService): string {
  const bits = [counted(row.count, "message", "messages")];
  const span = years(row);
  if (span) bits.push(span);
  if (row.kinds.length > 0) bits.push(row.kinds.join(", "));
  return bits.join(" · ");
}

export function Accounts() {
  const [tab, setTab] = useState<Tab>("scan");
  const [status, setStatus] = useState<ScanStatus | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    let gone = false;
    let timer = 0;
    async function tick() {
      try {
        const next = await unwrap(commands.gmailScanStatus());
        if (gone) return;
        setStatus(next);
        setError(null);
      } catch (err) {
        if (!gone) setError(err instanceof Error ? err.message : String(err));
      }
      if (!gone) timer = window.setTimeout(() => void tick(), 1000);
    }
    void tick();
    return () => {
      gone = true;
      window.clearTimeout(timer);
    };
  }, []);

  const phase = status?.phase ?? "need-archive";
  const services = status?.services ?? [];

  return (
    <div>
      <PageHeader
        eyebrow="De-Google Gmail"
        title="Accounts"
        lead="Find the services tied to this Gmail address."
      />
      <div className={styles.tabs} role="tablist">
        <button type="button" role="tab" aria-selected={tab === "checklist"} onClick={() => setTab("checklist")}>
          Checklist
        </button>
        <button type="button" role="tab" aria-selected={tab === "scan"} onClick={() => setTab("scan")}>
          {phase === "running" && status ? `Scan ${percent(status.done, status.total)}` : "Scan"}
        </button>
        <button type="button" role="tab" aria-selected={tab === "contacts"} onClick={() => setTab("contacts")}>
          Tell your contacts
        </button>
      </div>

      {tab === "scan" && (
        <>
          <StepHelp stepId="accounts.scan">{HELP}</StepHelp>
          {phase === "need-archive" && (
            <div className={styles.panel}>
              <p>The scan reads a Takeout archive you have already brought in.</p>
              <Button variant="primary" onClick={openPrepare}>
                Bring in a Takeout
              </Button>
            </div>
          )}
          {phase === "idle" && (
            <div className={styles.panel}>
              <p>This reads headers only. It does not send mail or change Gmail.</p>
              <Button variant="primary" onClick={() => void start()} disabled={busy}>
                Start the scan
              </Button>
            </div>
          )}
          {(phase === "running" || phase === "paused" || phase === "failed") && status && (
            <div className={styles.panel}>
              <div className={styles.progressHead}>
                <div>
                  <div className={styles.progressTitle}>
                    {phase === "paused" ? "Scan paused" : phase === "failed" ? "Scan stopped" : "Scanning your Takeout"}
                  </div>
                  <div className={styles.progressMeta}>
                    {status.total > 0
                      ? `${status.done.toLocaleString("en-US")} of ${status.total.toLocaleString("en-US")}`
                      : "Starting"}
                    {phase === "running" ? ` · ${percent(status.done, status.total)}` : ""}
                  </div>
                </div>
                {phase === "running" && (
                  <Button onClick={() => void pause()} disabled={busy}>
                    Pause
                  </Button>
                )}
                {phase === "paused" && (
                  <Button variant="primary" onClick={() => void resume()} disabled={busy}>
                    Resume
                  </Button>
                )}
                {phase === "failed" && (
                  <Button variant="primary" onClick={() => void start()} disabled={busy}>
                    Try again
                  </Button>
                )}
              </div>
              {phase === "failed" && status.message && (
                <p role="alert" className={styles.error}>
                  {status.message}
                </p>
              )}
            </div>
          )}
          {services.length > 0 && (
            <section>
              <h2 className={styles.listTitle}>{phase === "done" ? "Found" : "Found so far"}</h2>
              <ServiceList rows={services} />
              {phase === "done" && (
                <div className={styles.footer}>
                  <p>The checklist fills in as the scan goes.</p>
                  <Button onClick={() => setTab("checklist")}>Open checklist</Button>
                </div>
              )}
            </section>
          )}
          {phase === "done" && services.length === 0 && (
            <p>No services showed up in the headers. Mail you deleted cannot be found. You can add a service by name.</p>
          )}
        </>
      )}

      {tab === "checklist" && (
        <section>
          <p className={styles.note}>Changing the email on each service comes next. Nothing here is sent or changed.</p>
          {services.length === 0 ? (
            <p>The checklist fills in as the scan goes.</p>
          ) : (
            <ServiceList rows={services} />
          )}
        </section>
      )}

      {tab === "contacts" && (
        <p className={styles.note}>Telling your contacts comes next. Nothing is sent until you confirm.</p>
      )}

      {error && (
        <p role="alert" className={styles.error}>
          {error}
        </p>
      )}
    </div>
  );

  async function start() {
    setBusy(true);
    setError(null);
    try {
      setStatus(await unwrap(commands.gmailStartScan()));
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  }

  async function pause() {
    setBusy(true);
    try {
      await unwrap(commands.pauseJobs(PLUGIN));
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  }

  async function resume() {
    setBusy(true);
    try {
      await unwrap(commands.resumeJobs(PLUGIN));
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  }
}

function ServiceList({ rows }: { rows: FoundService[] }) {
  return (
    <ul className={styles.list}>
      {rows.map((row) => (
        <li key={row.organization}>
          <div>
            <div className={styles.name}>{row.name}</div>
            <div className={styles.sub}>{subtitle(row)}</div>
          </div>
          <Pill tone="neutral">Unsorted</Pill>
        </li>
      ))}
    </ul>
  );
}
