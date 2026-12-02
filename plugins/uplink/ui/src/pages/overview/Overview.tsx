import { useCallback, useEffect, useState } from "react";

import {
  commands,
  errorText,
  unwrap,
  PartLink,
  openPart,
  useLive,
  pluginJobs,
  type Finish as FinishState,
  type JobSnapshot,
  type MoveView,
  type PrepareStatus,
  type ProviderChoice,
  type ScanStatus,
  type Setup,
  type TellSummary,
} from "@freeorbit/plugin-client";
import { BlockGrid, Button, ErrorLine, linkClass, LoadFailed, OverviewBlock, PageHeader, Panel, Placeholder, Progress, SectionLabel } from "@freeorbit/ui-kit";

import { PLUGIN } from "../../plugin.ts";
import { jobMeta, watchState } from "../../text/format.ts";
import { StepHelp } from "../../parts/StepHelp.tsx";
import {
  accountsNote,
  accountsPart,
  bringStep,
  checkStep,
  accountsProgress,
  finishBeforeMove,
  finishWatchNote,
  filtersStep,
  forwardStep,
  itemStep,
  mailStep,
  movePart,
  moveSummary,
  NOT_STARTED,
  overallLine,
  overviewLead,
  PARTS,
  prepareSummary,
  scanNote,
  scanState,
  sizeStep,
  type AccountsPart,
} from "./overviewParts.ts";
import { firstWaitingStep } from "../move/moveSteps.ts";
import styles from "./Overview.module.css";

function partLink(part: string, label: string) {
  return (
    <PartLink className={linkClass("accent")} plugin={PLUGIN} part={part}>
      {label}
    </PartLink>
  );
}

/** Everything the overview blocks show, read in one poll. */
async function loadOverview() {
  const [status, choice, jobs, scan, setup] = await Promise.all([
    unwrap(commands.uplinkPrepareStatus()),
    unwrap(commands.uplinkProviderChoice()),
    unwrap(commands.listJobs()),
    unwrap(commands.uplinkScanStatus()),
    unwrap(commands.uplinkSetup()),
  ]);
  const move = await unwrap(commands.uplinkMoveState());
  const finish = await unwrap(commands.uplinkFinish());
  const tell = await unwrap(commands.uplinkTellSummary());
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
  const [tell, setTell] = useState<TellSummary | null>(null);
  const [journeyOpen, setJourneyOpen] = useState(false);
  // The blocks wait for the first read, so none draws Not started, or glows, before its state is known (UI-041).
  const [read, setRead] = useState(false);

  const openJourney = useCallback(() => {
    void unwrap(commands.uplinkStartJourney())
      .then(() => setJourneyOpen(true))
      .catch((err) => setError(errorText(err)));
  }, []);
  useEffect(openJourney, [openJourney]);

  const reload = useLive(loadOverview, pluginJobs(PLUGIN), {
    onData: (next) => {
      setError(null);
      setRead(true);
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
  const phase = status?.phase;
  const started = phase !== undefined && phase !== "none";
  const picked = choice?.providers.find((row) => row.id === choice.pickedId);
  const active = jobs.find((job) => job.state === "running" || job.state === "paused");
  const prepareDone = phase === "ready" && Boolean(setup?.address);
  const finished = finish?.retired != null;
  const accounts = accountsPart(scan?.services ?? [], scan?.phase, tell);
  const partsDone = [prepareDone, moveState?.checkDone, accounts.done, finished].filter(Boolean).length;
  const begun = Boolean(started || picked) || accounts.state !== "none";
  const movePartNow = movePart(moveState, site);
  const focus =
    prepareDone && !moveState?.checkDone
      ? { name: "Move", state: movePartNow.state, imports: moveState?.provider?.mailCopy === "import" }
      : null;
  const overall = overallLine(partsDone, begun, focus);

  return (
    <div className={styles.page}>
      <PageHeader
        path={[{ label: "Uplink" }]}
        title="Uplink"
        lead={overviewLead(tell?.oldAddress, setup?.address?.address)}
      />
      <StepHelp stepId="overview" title="About this plugin">
        Each block is one part of the move. Suggested next is only a hint. The app does not change or delete anything
        in Gmail.
      </StepHelp>
      <Panel tight className={styles.summary}>
        <div>
          <div className={styles.overallRow}>
            <SectionLabel as="span" flush>Overall</SectionLabel>
            <span className={styles.summaryValue}>{overall}</span>
          </div>
          <Progress className={styles.track} label="Parts done" value={partsDone} max={PARTS} tone="done" />
        </div>
        <div className={styles.running}>
          <SectionLabel flush>Running</SectionLabel>
          <div className={styles.summaryValue}>
            {active ? `${active.title}. ${jobMeta(active)}` : "Nothing running"}
          </div>
        </div>
      </Panel>
      {/* A first read that failed offers Try again, not a wait that never ends (UI-043). */}
      {!read && error ? (
        <LoadFailed title="Could not read your move" error={error} onRetry={journeyOpen ? reload : openJourney} />
      ) : !read ? (
        <Placeholder state="loading">Reading your move…</Placeholder>
      ) : (
      <BlockGrid>
        <PrepareBlock status={status} picked={picked?.name} setup={setup} done={prepareDone} />
        <MoveBlock moveState={moveState} setup={setup} site={site} suggested={prepareDone && !moveState?.checkDone} />
        <AccountsBlock accounts={accounts} scan={scan} fromGmail={Boolean(status?.mailFromGmail)} />
        <FinishBlock
          finish={finish}
          finished={finished}
          moveChecked={Boolean(moveState?.checkDone)}
          before={finishBeforeMove(Boolean(moveState), Boolean(moveState?.forward.turnedOn))}
        />
      </BlockGrid>
      )}
      {read && <ErrorLine text={error} className={styles.error} />}
    </div>
  );
}

/** The Prepare block: the mail, its size, the provider, and the new account. */
function PrepareBlock({
  status,
  picked,
  setup,
  done,
}: {
  status: PrepareStatus | null;
  picked: string | undefined;
  setup: Setup | null;
  done: boolean;
}) {
  const phase = status?.phase;
  const started = phase !== undefined && phase !== "none";
  return (
    <OverviewBlock
      title="Prepare"
      icon="prepare"
      status={done ? "Done" : started || picked ? "In progress" : NOT_STARTED}
      state={done ? "done" : started || picked ? "progress" : "none"}
      suggested={!done}
      summary={
        done
          ? prepareSummary(picked, setup?.address?.address, Boolean(status?.mailFromGmail))
          : "Bring in your mail, see the size of the job, pick a provider, and set up the new account."
      }
      steps={
        done
          ? [
              { label: "Bring in your mail", status: "Done", state: "done" },
              { label: "See the size of the job", status: "Done", state: "done" },
              { label: "Choose a provider", status: picked ?? "Done", state: "done" },
              { label: "Set up the new account", status: "Done", state: "done" },
            ]
          : [
              { label: "Bring in your mail", ...bringStep(phase) },
              { label: "See the size of the job", ...sizeStep(status) },
              { label: "Choose a provider", status: picked || NOT_STARTED, state: picked ? "done" : "none" },
              {
                label: "Set up the new account",
                status: setup?.address ? setup.address.address : setup ? "Waiting on you" : NOT_STARTED,
                state: setup?.address ? "done" : setup ? "waiting" : "none",
              },
            ]
      }
      action={
        <Button variant={done ? "quiet" : "primary"} onClick={() => openPart(PLUGIN, "prepare")}>
          {done ? "Open" : started || picked ? "Open Prepare" : "Start Prepare"}
        </Button>
      }
      note={done ? "Change the provider or your answers here." : "About 30 minutes, with breaks allowed."}
    />
  );
}

/** The Move block: each item once the move is ready, or the plan before that. */
function MoveBlock({
  moveState,
  setup,
  site,
  suggested,
}: {
  moveState: MoveView["state"] | null;
  setup: Setup | null;
  site: string;
  suggested: boolean;
}) {
  const part = movePart(moveState, site);
  const waiting = moveState ? firstWaitingStep(moveState, site) : null;
  return (
    <OverviewBlock
      suggested={suggested}
      title="Move"
      icon="move"
      status={part.status}
      state={part.state}
      summary={
        (moveState && moveSummary(moveState, site)) ??
        (moveState?.provider?.mailCopy === "import"
          ? `Bring mail, contacts and calendar into ${setup?.address?.address ?? "the new address"} with ${site}'s own import, then check the counts.`
          : "Copy mail, contacts and calendar, check the copy landed, then forward new mail.")
      }
      steps={
        moveState?.copy
          ? // A copy provider moves mail, contacts, and calendar in one go, so the frame gives them one row (gm-overview-waiting).
            [
              { label: "Mail, contacts and calendar", ...mailStep(moveState, site) },
              { label: "Check the copy", ...checkStep(moveState) },
              { label: "Forward new mail", ...forwardStep(moveState) },
              { label: "Filters and labels", ...filtersStep(moveState, site) },
            ]
          : moveState
          ? [
              { label: "Mail", ...mailStep(moveState, site) },
              { label: "Contacts", ...itemStep(moveState, site, "contacts") },
              { label: "Calendar", ...itemStep(moveState, site, "calendar") },
              { label: "Check the copy", ...checkStep(moveState) },
            ]
          : [
              { label: "Mail, contacts and calendar", status: NOT_STARTED, state: "none" },
              { label: "Check the copy", status: NOT_STARTED, state: "none" },
              { label: "Forward new mail", status: NOT_STARTED, state: "none" },
              { label: "Filters and labels", status: NOT_STARTED, state: "none" },
            ]
      }
      action={
        // The step that waits on the user is named, and Move opens on it (gm-overview-guided).
        waiting ? (
          <Button variant={suggested ? "primary" : "quiet"} onClick={() => openPart(PLUGIN, "move")}>
            Open {waiting.title}
          </Button>
        ) : (
          <Button onClick={() => openPart(PLUGIN, "move")}>{part.state === "none" ? "Open" : "Open Move"}</Button>
        )
      }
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
  );
}

/** The Accounts block: the scan, the services, and the people to tell. */
function AccountsBlock({
  accounts,
  scan,
  fromGmail,
}: {
  accounts: AccountsPart;
  scan: ScanStatus | null;
  fromGmail: boolean;
}) {
  const note = accountsNote(scan, fromGmail);
  const progress = scan?.phase === "done" ? accountsProgress(scan.services) : null;
  return (
    <OverviewBlock
      title="Accounts"
      icon="accounts"
      status={accounts.status}
      state={accounts.state}
      summary={
        progress ? (
          <div className={styles.progressLine}>
            <span>{progress.line}</span>
            <span className={styles.progressShare}>{Math.round(progress.share * 100)}%</span>
            <Progress className={styles.track} label={progress.line} value={progress.share} max={1} tone="progress" />
          </div>
        ) : (
          "Find the services tied to your Gmail, change the email on each one, and tell the people you choose."
        )
      }
      steps={[
        { label: "Scan for services", status: scanNote(scan), state: scanState(scan) },
        { label: "Change the email on each service", status: accounts.services, state: accounts.servicesState },
        { label: "Tell your contacts", status: accounts.tell, state: accounts.tellState },
      ]}
      action={<Button onClick={() => openPart(PLUGIN, "accounts")}>Open</Button>}
      note={
        note.needsMail ? (
          <>
            {note.text} {partLink("prepare", "Bring it in from Prepare")}
          </>
        ) : (
          note.text
        )
      }
    />
  );
}

/** The Finish block: watching for missed services, the last backup, and retiring Gmail. */
function FinishBlock({
  finish,
  finished,
  moveChecked,
  before,
}: {
  finish: FinishState | null;
  finished: boolean;
  moveChecked: boolean;
  /** The frames' words for watch and retire before the move is done. */
  before: { watch: string; retire: string } | null;
}) {
  const started = Boolean(finish && (finish.backup !== "not-started" || finish.watch.pending.length > 0));
  return (
    <OverviewBlock
      title="Finish"
      icon="finish"
      status={finished ? "Done" : started ? "In progress" : NOT_STARTED}
      state={finished ? "done" : started ? "progress" : "none"}
      summary="Catch services you missed, take a final Google backup, then keep Gmail dormant or delete it."
      steps={[
        {
          label: "Watch for services you missed",
          status: before && !finished ? before.watch : finishWatchNote(finish),
          state: before && !finished ? "none" : finish ? watchState(finish) : "none",
        },
        {
          label: "Final Takeout backup",
          status: finish?.backup === "done" ? "Done" : finish?.backup === "skipped" ? "Skipped" : "Can start any time",
          state: finish?.backup === "done" ? "done" : finish?.backup === "skipped" ? "skipped" : "none",
        },
        {
          label: "Retire Gmail",
          status: finished ? "Done" : before ? before.retire : finish?.backup === "not-started" ? "Waits for the backup" : "Ready",
          state: finished ? "done" : before || finish?.backup === "not-started" ? "none" : "waiting",
        },
      ]}
      action={<Button onClick={() => openPart(PLUGIN, "finish")}>{finished ? "Open Finish" : "Open"}</Button>}
      note={
        moveChecked || finished ? (
          "Watching keeps going while the app is open."
        ) : (
          <>
            {before?.watch === "Needs forwarding on" ? "Watching starts when forwarding is on." : "Retiring needs the move first."}{" "}
            {partLink("move", "Go to Move")}
          </>
        )
      }
    />
  );
}
