import { useCallback, useEffect, useState } from "react";

import {
  commands,
  errorText,
  unwrap,
  useLive,
  pluginData,
  type DownlinkOverview,
  type RequestRow,
} from "@freeorbit/plugin-client";
import { ErrorLine, LoadFailed, PageHeader, Placeholder } from "@freeorbit/ui-kit";

import { PLUGIN } from "../../plugin.ts";
import { StepHelp } from "../../parts/StepHelp.tsx";
import { LateAndSoon } from "./LateAndSoon.tsx";
import { OverviewBlocks } from "./OverviewBlocks.tsx";
import { checksDue } from "../requests/follow/followLines.ts";
import { companiesLine, dueSoon, lateRows } from "../requests/rows.ts";
import { today } from "../../text/today.ts";
import styles from "./Overview.module.css";

/** The overview's data: start the journey once, then poll the overview and the requests. */
function useOverviewData() {
  const [error, setError] = useState<string | null>(null);
  const [view, setView] = useState<{ overview: DownlinkOverview; rows: RequestRow[] } | null>(null);
  const [journeyOpen, setJourneyOpen] = useState(false);

  const openJourney = useCallback(() => {
    void unwrap(commands.downlinkStartJourney())
      .then(() => setJourneyOpen(true))
      .catch((err) => setError(errorText(err)));
  }, []);
  useEffect(openJourney, [openJourney]);

  const reload = useLive(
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
  // A first read that failed runs again from where it stopped (UI-043).
  return { view, error, retry: journeyOpen ? reload : openJourney };
}

/**
 * The Downlink overview (dr-overview-start, dr-overview): late and due soon,
 * with any check due, then the four blocks, worked out from today's date on
 * each open (DR-01, DR-15).
 */
export function Overview() {
  const { view, error, retry } = useOverviewData();
  const residence = view?.overview.residence ?? null;
  const rows = view?.rows ?? [];
  const companies = view?.overview.companies ?? 0;
  const now = today();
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
      {!view && error ? (
        <LoadFailed title="Could not read your requests" error={error} onRetry={retry} />
      ) : !view ? (
        <Placeholder state="loading">Reading your requests…</Placeholder>
      ) : (
        <OverviewBlocks residence={residence} rows={rows} companies={companies} now={now} />
      )}
      {view && <ErrorLine text={error} />}
    </div>
  );
}
