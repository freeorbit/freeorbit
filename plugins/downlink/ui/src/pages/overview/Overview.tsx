import { useEffect, useState, type ReactNode } from "react";

import {
  commands,
  errorText,
  openPart,
  PartLink,
  unwrap,
  useLive,
  pluginData,
  type DownlinkOverview,
  type RequestRow,
} from "@freeorbit/plugin-client";
import { BlockGrid, Button, ErrorLine, OverviewBlock, linkClass, PageHeader, Placeholder } from "@freeorbit/ui-kit";

import { PLUGIN } from "../../plugin.ts";
import { StepHelp } from "../../parts/StepHelp.tsx";
import { residenceStep } from "../../text/countries.ts";
import { LateAndSoon } from "./LateAndSoon.tsx";
import { blocks, blockStatuses, blockSteps, followSteps, more, suggest, type Suggestion } from "./overviewParts.ts";
import { checksDue, closedLine } from "../requests/follow/followLines.ts";
import { openRequests } from "../requests/opening.ts";
import { companiesLine, dueSoon, lateRows, rowKey } from "../requests/rows.ts";
import { today } from "../../text/today.ts";
import styles from "./Overview.module.css";

/** A regulator's name after "and", such as "the Information Commissioner's Office". */
function theName(name: string): string {
  return name.startsWith("The ") ? `the ${name.slice(4)}` : `the ${name}`;
}

/** A block's button: the suggested action on the suggested block, else Open, each on the request it names (MOD-062). */
function blockAction(block: Suggestion["block"], next: Suggestion, first: RequestRow | undefined): ReactNode {
  const suggested = next.block === block;
  const row = suggested ? (next.row ?? first) : first;
  return (
    <Button variant={suggested ? "primary" : "quiet"} onClick={() => openRequests(PLUGIN, row ? rowKey(row) : null)}>
      {suggested ? next.action : "Open"}
    </Button>
  );
}

/** The overview's data: start the journey once, then poll the overview and the requests. */
function useOverviewData() {
  const [error, setError] = useState<string | null>(null);
  const [view, setView] = useState<{ overview: DownlinkOverview; rows: RequestRow[] } | null>(null);
  const [journeyOpen, setJourneyOpen] = useState(false);

  useEffect(() => {
    void unwrap(commands.downlinkStartJourney())
      .then(() => setJourneyOpen(true))
      .catch((err) => setError(errorText(err)));
  }, []);

  useLive(
    async () => {
      const [overview, rows] = await Promise.all([unwrap(commands.downlinkOverview()), unwrap(commands.downlinkRequests(today()))]);
      return { overview, rows };
    },
    pluginData(PLUGIN),
    {
      onData: (next) => {
        setError(null);
        setView(next);
      },
      onError: (err) => setError(errorText(err)),
    },
    journeyOpen,
  );
  return { view, error };
}

/**
 * The Downlink overview (dr-overview-start, dr-overview): late and due soon,
 * with any check due, then the four blocks, worked out from today's date on
 * each open (DR-01, DR-15).
 */
export function Overview() {
  const { view, error } = useOverviewData();
  const residence = view?.overview.residence ?? null;
  const rows = view?.rows ?? [];
  const companies = view?.overview.companies ?? 0;
  const now = today();
  const next = suggest(residence, rows, now);
  const closed = closedLine(rows);
  const { ask, wait, follow } = blocks(rows);
  const status = blockStatuses(residence, rows);
  const lead = residence?.law
    ? `Ask companies what they hold about you. ${companiesLine(companies)}, under the ${residence.law.name}, from ${residence.countryInSentence}.`
    : "Ask companies what they hold about you, and keep every deadline. Start with where you live.";

  return (
    <div className={styles.page}>
      <PageHeader path={[{ label: "Downlink" }]} title="Downlink" lead={lead} />
      <StepHelp stepId="overview" title="About this plugin">
        {/* Before any request, the rights; once there are some, what the blocks hold (dr-overview-start, dr-overview). */}
        {rows.length === 0
          ? "The law gives you the right to a copy of your data, to have it deleted, to stop marketing, and to correct it. Downlink writes each request and keeps its dates. You send each letter yourself, and what you enter stays on this computer."
          : "Each block holds the requests at that stage. Downlink never sends anything for you: you send each letter and mark it sent. What you enter stays on this computer."}
      </StepHelp>
      <LateAndSoon rows={[...lateRows(rows), ...dueSoon(rows, now), ...checksDue(rows, now)]} today={now} />
      {/* The blocks wait for the first read, so none draws Not started, or glows, before its state is known (UI-041). */}
      {!view ? (
        <Placeholder state="loading">Reading your requests…</Placeholder>
      ) : (
      <BlockGrid>
        <OverviewBlock
          title="Prepare"
          icon="prepare"
          status={status.prepare.text}
          state={status.prepare.state}
          suggested={next.block === "prepare"}
          summary={
            residence?.law && residence.regulator
              ? `You live in ${residence.countryInSentence}, so the ${residence.law.name} applies and ${theName(residence.regulator.name)} takes complaints.`
              : "Say where you live, so the right law, deadlines, and regulator apply. Then pick the companies to ask."
          }
          steps={[
            { label: "Where you live", status: residenceStep(residence).note, state: residenceStep(residence).state },
            { label: "Companies", status: companies ? String(companies) : "None yet", state: companies ? "done" : "none" },
          ]}
          action={
            <Button variant={next.block === "prepare" ? "primary" : "quiet"} onClick={() => openPart(PLUGIN, "prepare")}>
              {next.block === "prepare" ? next.action : "Open"}
            </Button>
          }
          note={residence ? "Add a company or change where you live." : "One question. You can change it later."}
        />
        <OverviewBlock
          title="Ask"
          icon="request"
          status={status.ask.text}
          state={status.ask.state}
          suggested={next.block === "ask"}
          summary="Choose what to ask each company, read the letter, and send it yourself."
          steps={ask.length ? blockSteps(ask) : [{ label: "Requests", status: rows.length ? "All sent" : "Needs a company", state: rows.length ? "done" : "none" }]}
          action={blockAction("ask", next, ask[0])}
          note={
            rows.length === 0 ? (
              <>
                Needs a company first.{" "}
                <PartLink className={linkClass("accent")} plugin={PLUGIN} part="prepare">
                  Go to Prepare
                </PartLink>
              </>
            ) : (
              "Nothing is due until you send."
            )
          }
        />
        <OverviewBlock
          title="Wait"
          icon="deadline"
          status={status.wait.text}
          state={status.wait.state}
          suggested={next.block === "wait"}
          summary="Each company has a legal deadline to answer, usually one month. Mark what they do as it happens."
          steps={wait.length ? blockSteps(wait) : [{ label: "Answers due", status: "Nothing sent yet", state: "none" }]}
          action={blockAction("wait", next, wait[0])}
          aside={more(wait, "due later")}
          note={wait.length ? "A late company moves to Follow up." : "Starts when you mark a letter sent."}
        />
        <OverviewBlock
          title="Follow up"
          icon="followUp"
          status={status.follow.text}
          state={status.follow.state}
          suggested={next.block === "follow"}
          summary="Remind a late company, complain to the regulator, close a request, or check again months later."
          steps={[
            ...(follow.length ? followSteps(follow, now) : [{ label: "Reminders and complaints", status: "Nothing late", state: "none" as const }]),
            { label: "Closed", status: closed.text, state: closed.state },
          ]}
          action={blockAction("follow", next, follow[0])}
          aside={more(follow, "need you")}
          note={
            next.block === "follow" && next.action.startsWith("Remind")
              ? "You send the reminder yourself."
              : next.block === "follow" && next.action.startsWith("Complain")
                ? "You send the complaint through the regulator's page."
                : follow.length
                  ? "Open a request to see what is late or missing."
                  : "Only when a company is late or answers badly."
          }
        />
      </BlockGrid>
      )}
      <ErrorLine text={error} />
    </div>
  );
}
