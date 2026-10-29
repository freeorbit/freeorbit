import { useEffect, useState } from "react";

import {
  commands,
  unwrap,
  type JobSnapshot,
  type PrepareStatus,
  type ProviderChoice,
  type ScanStatus,
  type Setup,
} from "@dealphabet/plugin-client";
import { Button, OverviewBlock, PageHeader } from "@dealphabet/ui-kit";

import { bringNote, jobMeta, percent, sizeNote } from "../format.ts";
import { StepHelp } from "../StepHelp.tsx";
import styles from "./Overview.module.css";

const PLUGIN = "degoogle-gmail";

function openPart(part: string) {
  window.location.hash = `/plugins/${PLUGIN}/${part}`;
}

function partLink(part: string, label: string) {
  return (
    <a
      href={`#/plugins/${PLUGIN}/${part}`}
      onClick={(event) => {
        event.preventDefault();
        openPart(part);
      }}
    >
      {label}
    </a>
  );
}

const NOT_STARTED = "Not started";

function scanNote(scan: ScanStatus | null): string {
  if (!scan || scan.phase === "need-archive" || scan.phase === "idle") return NOT_STARTED;
  if (scan.phase === "running") return percent(scan.done, scan.total);
  if (scan.phase === "paused") return "Paused";
  if (scan.phase === "failed") return "Stopped";
  if (scan.services.length === 0) return "None found";
  return `${scan.services.length} found`;
}

// gm-overview. APP-09 opens here. Prepare is the suggested next part. The
// Takeout read feeds the Prepare block and the running strip (GM-01, GM-02).
export function Overview() {
  const [error, setError] = useState<string | null>(null);
  const [status, setStatus] = useState<PrepareStatus | null>(null);
  const [choice, setChoice] = useState<ProviderChoice | null>(null);
  const [jobs, setJobs] = useState<JobSnapshot[]>([]);
  const [scan, setScan] = useState<ScanStatus | null>(null);
  const [setup, setSetup] = useState<Setup | null>(null);

  useEffect(() => {
    let gone = false;
    let timer = 0;
    async function tick() {
      try {
        await unwrap(commands.gmailStartJourney());
        const [nextStatus, nextChoice, nextJobs, nextScan, nextSetup] = await Promise.all([
          unwrap(commands.gmailPrepareStatus()),
          unwrap(commands.gmailProviderChoice()),
          unwrap(commands.listJobs()),
          unwrap(commands.gmailScanStatus()),
          unwrap(commands.gmailSetup()),
        ]);
        if (gone) return;
        setError(null);
        setStatus(nextStatus);
        setChoice(nextChoice);
        setJobs(nextJobs.filter((job) => job.pluginId === PLUGIN));
        setScan(nextScan);
        setSetup(nextSetup);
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

  const phase = status?.phase;
  const started = phase !== undefined && phase !== "none";
  const picked = choice?.providers.find((row) => row.id === choice.pickedId);
  const active = jobs.find((job) => job.state === "running" || job.state === "paused");
  const overall = started || picked ? "In progress" : NOT_STARTED;

  return (
    <div>
      <PageHeader
        title="De-Google Gmail"
        lead="Move your Gmail to a new provider. Do the parts in any order. A part that needs another one first says so."
      />
      <StepHelp stepId="overview" title="About this plugin">
        Each block is one part of the move. Suggested next is only a hint. The app does not change or delete anything
        in Gmail.
      </StepHelp>
      <div className={styles.summary}>
        <div>
          <div className={styles.summaryLabel}>Overall</div>
          <div className={styles.summaryValue}>{overall}. 0 of 4 parts done.</div>
          <div className={styles.track} />
        </div>
        <div className={styles.running}>
          <div className={styles.summaryLabel}>Running</div>
          <div className={styles.summaryValue}>
            {active ? `${active.title}. ${jobMeta(active)}` : "Nothing running"}
          </div>
        </div>
      </div>
      <div className={styles.grid}>
        <OverviewBlock
          title="Prepare"
          status={started || picked ? "In progress" : NOT_STARTED}
          suggested
          summary="Bring in a Takeout archive, see the size of the job, pick a provider, and set up the new account."
          steps={[
            { label: "Bring in your Takeout", status: bringNote(phase) === "Not yet" ? NOT_STARTED : bringNote(phase) },
            { label: "See the size of the job", status: sizeNote(status?.summary, phase) === "Not yet" ? NOT_STARTED : sizeNote(status?.summary, phase) },
            { label: "Choose a provider", status: picked ? picked.name : NOT_STARTED },
            {
              label: "Set up the new account",
              status: setup?.address ? setup.address.address : setup ? "Waiting on you" : NOT_STARTED,
            },
          ]}
          action={
            <Button variant="primary" onClick={() => openPart("prepare")}>
              {started || picked ? "Open Prepare" : "Start Prepare"}
            </Button>
          }
          note="About 30 minutes, with breaks allowed."
        />
        <OverviewBlock
          title="Move"
          status={NOT_STARTED}
          summary="Copy mail, contacts and calendar, check the copy landed, then forward new mail."
          steps={[
            { label: "Mail, contacts and calendar", status: NOT_STARTED },
            { label: "Check the copy", status: NOT_STARTED },
            { label: "Forward new mail", status: NOT_STARTED },
            { label: "Filters and labels", status: NOT_STARTED },
          ]}
          action={<Button onClick={() => openPart("move")}>Open</Button>}
          note={<>Needs the new account. {partLink("prepare", "Set it up in Prepare")}</>}
        />
        <OverviewBlock
          title="Accounts"
          status={NOT_STARTED}
          summary="Find the services tied to your Gmail, change the email on each one, and tell the people you choose."
          steps={[
            { label: "Scan for services", status: scanNote(scan) },
            { label: "Change the email on each service", status: NOT_STARTED },
            { label: "Tell your contacts", status: NOT_STARTED },
          ]}
          action={<Button onClick={() => openPart("accounts")}>Open</Button>}
          note={
            phase === "ready" ? (
              "Scan the archive for services."
            ) : (
              <>Needs a Takeout archive. {partLink("prepare", "Bring it in from Prepare")}</>
            )
          }
        />
        <OverviewBlock
          title="Finish"
          status={NOT_STARTED}
          summary="Catch services you missed, take a final Google backup, then keep Gmail dormant or delete it."
          steps={[
            { label: "Watch for services you missed", status: NOT_STARTED },
            { label: "Final Takeout backup", status: "Can start any time" },
            { label: "Retire Gmail", status: NOT_STARTED },
          ]}
          action={<Button onClick={() => openPart("finish")}>Open</Button>}
          note={<>Retiring needs the move first. {partLink("move", "Go to Move")}</>}
        />
      </div>
      {error && (
        <p role="alert" className={styles.error}>
          {error}
        </p>
      )}
    </div>
  );
}
