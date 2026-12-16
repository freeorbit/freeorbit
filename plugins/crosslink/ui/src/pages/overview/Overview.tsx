import { commands, type CrosslinkOverview, type CrosslinkState, openPart, pluginData, unwrap, useJourneyLive } from "@freeorbit/plugin-client";
import { BlockGrid, Button, ErrorLine, LoadFailed, OverviewBlock, type OverviewStep, PageHeader, Placeholder, type StatusState } from "@freeorbit/ui-kit";

import { PLUGIN } from "../../plugin.ts";
import { StepHelp } from "../../parts/StepHelp.tsx";
import { prepareAction, type PrepareStepId, prepareStepViews, stateTag } from "../../text/lines.ts";
import styles from "./Overview.module.css";

/** A block's state as its tag shows it. */
function tag(state: CrosslinkState): { status: string; state: StatusState } {
  const { text, state: shown } = stateTag(state);
  return { status: text, state: shown };
}

const LABELS: Record<PrepareStepId, string> = {
  sources: "Where your sign-ins are",
  manager: "Choose a manager",
  setup: "Set it up",
  codes: "Where codes go",
};

/** Prepare's steps as pw-overview-start draws them: done, Waiting on you for set-up, else Not started. */
function prepareSteps(view: CrosslinkOverview): OverviewStep[] {
  return prepareStepViews(view.prepare, view.sources.length).map((step) => ({
    label: LABELS[step.id],
    ...(step.done
      ? { status: step.done, state: "done" as const }
      : step.id === "setup" && step.ready
        ? { status: "Waiting on you", state: "waiting" as const }
        : { status: "Not started", state: "none" as const }),
  }));
}

/** A block whose part comes with a later chunk (UI-063): Move and Clean up with CH-98 to CH-101, Strengthen with CH-102. Its Open waits, and its note says what fills it. */
function LaterBlock({ title, icon, state, summary, note, suggested }: { title: string; icon: "move" | "cleanUp" | "strengthen"; state: CrosslinkState; summary: string; note: string; suggested: boolean }) {
  return (
    <OverviewBlock
      title={title}
      icon={icon}
      {...tag(state)}
      suggested={suggested}
      summary={summary}
      steps={[]}
      action={
        <Button variant="quiet" disabled>
          Open
        </Button>
      }
      note={note}
    />
  );
}

function Blocks({ view }: { view: CrosslinkOverview }) {
  const next = view.next;
  const prepareSuggested = next.block === "prepare";
  return (
    <BlockGrid>
      <OverviewBlock
        title="Prepare"
        icon="prepare"
        {...tag(view.prepare.state)}
        suggested={prepareSuggested}
        summary="Say where your sign-ins are saved, choose a password manager and where your codes go, and set it up."
        steps={prepareSteps(view)}
        action={
          <Button variant={prepareSuggested ? "primary" : "quiet"} onClick={() => openPart(PLUGIN, "prepare")}>
            {prepareSuggested ? prepareAction(view.prepare) : "Open"}
          </Button>
        }
        note="Nothing is read from your browsers."
      />
      <LaterBlock
        title="Move"
        icon="move"
        state={view.moveState}
        suggested={next.block === "move"}
        summary="For each source: export, import into the manager, check the count, then delete the export."
        note={view.sources.length ? "Each source's steps come in the next version." : "Opens once you have a source."}
      />
      <LaterBlock
        title="Clean up"
        icon="cleanUp"
        state={view.cleanUpState}
        suggested={next.block === "clean-up"}
        summary="Remove what moved from each browser and old authenticator, after the checks."
        note="Nothing is removed before it is checked."
      />
      <LaterBlock
        title="Strengthen"
        icon="strengthen"
        state={view.strengthenState}
        suggested={next.block === "strengthen"}
        summary="Your sites, most important first: change reused passwords, turn on two-factor, close what you no longer use."
        note={
          view.sitesToDo
            ? `${view.sitesToDo} to do, ${view.sitesImportant} important or starred.`
            : "Fills in from the exports you bring in."
        }
      />
    </BlockGrid>
  );
}

/**
 * The Crosslink overview (pw-overview-start): the four blocks, each with its
 * state, and one suggested next step (PW-01). Works with the assistant off.
 */
export function Overview() {
  const { view, error, retry } = useJourneyLive(
    () => unwrap(commands.crosslinkStartJourney()),
    () => unwrap(commands.crosslinkOverview()),
    pluginData(PLUGIN),
  );
  return (
    <div className={styles.page}>
      <PageHeader path={[{ label: "Crosslink" }]} title="Crosslink" lead="Move your passwords and two-factor codes to apps you choose." />
      <StepHelp stepId="overview" title="About this plugin">
        Crosslink moves your saved passwords and two-factor codes into apps you choose, then clears them from where they were. It never holds a password, never signs in anywhere for you, and what it keeps stays on this computer.
      </StepHelp>
      {/* The blocks wait for the first read, so none draws Not started before its state is known (UI-041). */}
      {!view && error ? (
        <LoadFailed title="Could not read where your move stands" error={error} onRetry={retry} />
      ) : !view ? (
        <Placeholder state="loading">Reading where your move stands…</Placeholder>
      ) : (
        <Blocks view={view} />
      )}
      {view && <ErrorLine text={error} />}
    </div>
  );
}
