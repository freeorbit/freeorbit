import { useEffect, useState } from "react";

import {
  commands,
  errorText,
  openPart,
  partHref,
  percent,
  unwrap,
  usePolled,
  type Finish as FinishState,
  type ItemStatus,
  type JobSnapshot,
  type MoveView,
  type PrepareStatus,
  type ProviderChoice,
  type ScanStatus,
  type Setup,
  type Tell,
} from "@dealphabet/plugin-client";
import { BlockGrid, Button, ErrorLine, OverviewBlock, PageHeader, type StatusState } from "@dealphabet/ui-kit";

import { PLUGIN } from "../plugin.ts";
import { bringNote, jobMeta, sizeNote, watchState } from "../format.ts";
import { StepHelp } from "../StepHelp.tsx";
import { accountsPart } from "./overviewParts.ts";
import styles from "./Overview.module.css";

function partLink(part: string, label: string) {
  return (
    <a
      href={partHref(PLUGIN, part)}
      onClick={(event) => {
        event.preventDefault();
        openPart(PLUGIN, part);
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

// Where the scan stands, for its status icon and color.
function scanState(scan: ScanStatus | null): StatusState {
  if (!scan || scan.phase === "need-archive" || scan.phase === "idle") return "none";
  if (scan.phase === "running") return "progress";
  if (scan.phase === "paused") return "waiting";
  if (scan.phase === "failed") return "failed";
  return "done";
}

/** Everything the overview blocks show, read in one poll. */
async function loadOverview() {
  const [status, choice, jobs, scan, setup] = await Promise.all([
    unwrap(commands.gmailPrepareStatus()),
    unwrap(commands.gmailProviderChoice()),
    unwrap(commands.listJobs()),
    unwrap(commands.gmailScanStatus()),
    unwrap(commands.gmailSetup()),
  ]);
  const move = await unwrap(commands.gmailMoveState());
  const finish = await unwrap(commands.gmailFinish());
  const tell = await unwrap(commands.gmailTellState());
  return { status, choice, jobs, scan, setup, move, finish, tell };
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
  const [move, setMove] = useState<MoveView | null>(null);
  const [finish, setFinish] = useState<FinishState | null>(null);
  const [tell, setTell] = useState<Tell | null>(null);
  const [journeyOpen, setJourneyOpen] = useState(false);

  useEffect(() => {
    void unwrap(commands.gmailStartJourney())
      .then(() => setJourneyOpen(true))
      .catch((err) => setError(errorText(err)));
  }, []);

  const pollEvery = (last: Awaited<ReturnType<typeof loadOverview>> | null) =>
    last?.jobs.some((job) => job.state === "running") ? 1000 : 5000;

  usePolled(loadOverview, pollEvery, {
    onData: (next) => {
      setError(null);
      setStatus(next.status);
      setChoice(next.choice);
      setJobs(next.jobs.filter((job) => job.pluginId === PLUGIN));
      setScan(next.scan);
      setSetup(next.setup);
      setMove(next.move);
      setFinish(next.finish);
      setTell(next.tell);
    },
    onError: (err) => setError(errorText(err)),
  }, journeyOpen);

  const moveState = setup?.address && move?.state.ready ? move.state : null;
  const site = move?.state.provider?.siteName ?? "Your provider";
  const moveStarted = Boolean(
    moveState &&
      [moveState.mail, moveState.contactsItem, moveState.calendar].some((item) => item.state !== "not-started"),
  );
  const phase = status?.phase;
  const started = phase !== undefined && phase !== "none";
  const picked = choice?.providers.find((row) => row.id === choice.pickedId);
  const active = jobs.find((job) => job.state === "running" || job.state === "paused");
  const prepareDone = phase === "ready" && Boolean(setup?.address);
  const finished = finish?.retired != null;
  const accounts = accountsPart(scan?.services ?? [], scan?.phase === "done", tell);
  const partsDone = [prepareDone, moveState?.checkDone, accounts.done, finished].filter(Boolean).length;
  const overall = started || picked ? "In progress" : NOT_STARTED;
  const finishStarted = Boolean(finish && (finish.backup !== "not-started" || finish.watch.pending.length > 0));

  return (
    <div>
      <PageHeader
        path={[{ label: "De-Google Gmail" }]}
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
          <div className={styles.summaryValue}>
            {overall}. {partsDone} of 4 parts done.
          </div>
          <div className={styles.track}>
            <span style={{ width: `${partsDone * 25}%` }} />
          </div>
        </div>
        <div className={styles.running}>
          <div className={styles.summaryLabel}>Running</div>
          <div className={styles.summaryValue}>
            {active ? `${active.title}. ${jobMeta(active)}` : "Nothing running"}
          </div>
        </div>
      </div>
      <BlockGrid>
        <OverviewBlock
          title="Prepare"
          icon="prepare"
          status={prepareDone ? "Done" : started || picked ? "In progress" : NOT_STARTED}
          state={prepareDone ? "done" : started || picked ? "progress" : "none"}
          suggested={!prepareDone}
          summary="Bring in your mail, see the size of the job, pick a provider, and set up the new account."
          steps={[
            {
              label: "Bring in your mail",
              status: bringNote(phase) === "Not yet" ? NOT_STARTED : bringNote(phase),
              state: phase === "ready" ? "done" : started ? "progress" : "none",
            },
            {
              label: "See the size of the job",
              status:
                sizeNote(status?.summary, phase) === "Not yet"
                  ? NOT_STARTED
                  : sizeNote(status?.summary, phase, status?.mailFromGmail),
              state: phase === "ready" ? "done" : "none",
            },
            { label: "Choose a provider", status: picked ? picked.name : NOT_STARTED, state: picked ? "done" : "none" },
            {
              label: "Set up the new account",
              status: setup?.address ? setup.address.address : setup ? "Waiting on you" : NOT_STARTED,
              state: setup?.address ? "done" : setup ? "waiting" : "none",
            },
          ]}
          action={
            <Button variant="primary" onClick={() => openPart(PLUGIN, "prepare")}>
              {started || picked ? "Open Prepare" : "Start Prepare"}
            </Button>
          }
          note="About 30 minutes, with breaks allowed."
        />
        <OverviewBlock
          suggested={prepareDone && !moveState?.checkDone}
          title="Move"
          icon="move"
          status={moveStarted ? "In progress" : NOT_STARTED}
          state={moveStarted ? "progress" : "none"}
          summary={
            moveState?.provider?.mailCopy === "import"
              ? `Bring mail, contacts and calendar into ${setup?.address?.address ?? "the new address"} with ${site}'s own import, then check the counts.`
              : "Copy mail, contacts and calendar, check the copy landed, then forward new mail."
          }
          steps={
            moveState
              ? [
                  { label: "Mail", status: moveNote(moveState.mail, site), state: itemState(moveState.mail) },
                  { label: "Contacts", status: moveNote(moveState.contactsItem, site), state: itemState(moveState.contactsItem) },
                  { label: "Calendar", status: moveNote(moveState.calendar, site), state: itemState(moveState.calendar) },
                  {
                    label: "Check the copy",
                    status: moveState.checkDone
                      ? "Done"
                      : moveState.provider?.mailCopy === "imap"
                        ? "After the copy"
                        : "After an import",
                    state: moveState.checkDone ? "done" : "none",
                  },
                ]
              : [
                  { label: "Mail, contacts and calendar", status: NOT_STARTED, state: "none" },
                  { label: "Check the copy", status: NOT_STARTED, state: "none" },
                  { label: "Forward new mail", status: NOT_STARTED, state: "none" },
                  { label: "Filters and labels", status: NOT_STARTED, state: "none" },
                ]
          }
          action={<Button onClick={() => openPart(PLUGIN, "move")}>{moveStarted ? "Open Move" : "Open"}</Button>}
          note={
            setup?.address ? (
              moveState?.provider?.mailCopy === "imap" ? (
                "The copy keeps going if you leave."
              ) : (
                `${site} does the import. Nothing runs here.`
              )
            ) : (
              <>Needs the new account. {partLink("prepare", "Set it up in Prepare")}</>
            )
          }
        />
        <OverviewBlock
          title="Accounts"
          icon="accounts"
          status={accounts.status}
          state={accounts.state}
          summary="Find the services tied to your Gmail, change the email on each one, and tell the people you choose."
          steps={[
            { label: "Scan for services", status: scanNote(scan), state: scanState(scan) },
            { label: "Change the email on each service", status: accounts.services, state: accounts.servicesState },
            { label: "Tell your contacts", status: accounts.tell, state: accounts.tellState },
          ]}
          action={<Button onClick={() => openPart(PLUGIN, "accounts")}>Open</Button>}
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
          icon="finish"
          status={finished ? "Done" : finishStarted ? "In progress" : NOT_STARTED}
          state={finished ? "done" : finishStarted ? "progress" : "none"}
          summary="Catch services you missed, take a final Google backup, then keep Gmail dormant or delete it."
          steps={[
            { label: "Watch for services you missed", status: finishWatchNote(finish), state: finish ? watchState(finish) : "none" },
            {
              label: "Final Takeout backup",
              status: finish?.backup === "done" ? "Done" : finish?.backup === "skipped" ? "Skipped" : "Can start any time",
              state: finish?.backup === "done" ? "done" : finish?.backup === "skipped" ? "skipped" : "none",
            },
            {
              label: "Retire Gmail",
              status: finished ? "Done" : finish?.backup === "not-started" ? "Waits for the backup" : "Ready",
              state: finished ? "done" : finish?.backup === "not-started" ? "none" : "waiting",
            },
          ]}
          action={<Button onClick={() => openPart(PLUGIN, "finish")}>{finished ? "Open Finish" : "Open"}</Button>}
          note={
            moveState?.checkDone || finished ? (
              "Watching keeps going while the app is open."
            ) : (
              <>Retiring is best after the move. {partLink("move", "Go to Move")}</>
            )
          }
        />
      </BlockGrid>
      <ErrorLine text={error} className={styles.error} />
    </div>
  );
}

function finishWatchNote(finish: FinishState | null): string {
  if (!finish) return NOT_STARTED;
  const waiting = finish.watch.pending.length;
  if (waiting > 0) return `${waiting} to review`;
  if (finish.watch.mode === "takeout") return "Needs a newer Takeout";
  return finish.watch.stopped ? "Stopped" : "Watching";
}

// Where one moved item stands, for its status icon and color.
function itemState(item: ItemStatus): StatusState {
  switch (item.state) {
    case "saving":
      return "progress";
    case "paused":
    case "saved":
      return "waiting";
    case "failed":
      return "failed";
    case "imported":
      return "done";
    case "skipped":
      return "skipped";
    default:
      return "none";
  }
}

function moveNote(item: ItemStatus, site: string): string {
  switch (item.state) {
    case "saving":
      return "Saving the file";
    case "paused":
      return "Saving paused";
    case "failed":
      return "Could not save";
    case "saved":
      return "File saved. Waiting on you.";
    case "imported":
      return `Done. Imported in ${item.importedInto ?? site}.`;
    case "skipped":
      return "Skipped";
    default:
      return "Not started";
  }
}
