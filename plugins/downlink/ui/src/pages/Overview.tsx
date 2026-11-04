import { useEffect, useState } from "react";

import {
  commands,
  errorText,
  openPart,
  type DownlinkOverview,
  type RequestRow,
  unwrap,
  usePolled,
} from "@freeorbit/plugin-client";
import { BlockGrid, Button, ErrorLine, OverviewBlock, PageHeader, SectionLabel, Status, type OverviewStep } from "@freeorbit/ui-kit";

import { PLUGIN } from "../plugin.ts";
import { StepHelp } from "../StepHelp.tsx";
import { mediumDate, shortDate } from "./companyLines.ts";
import { residenceStep } from "./countries.ts";
import { blocks, suggest } from "./overviewParts.ts";
import { inDaysLine, lateLine, rowStatus } from "./requests/progressLines.ts";
import { dueSoon, lateRows } from "./requests/rows.ts";
import { today } from "./today.ts";
import styles from "./Overview.module.css";

const NOT_STARTED = "Not started";

/** A regulator's name after "and", such as "the Information Commissioner's Office". */
function theName(name: string): string {
  return name.startsWith("The ") ? `the ${name.slice(4)}` : `the ${name}`;
}

/** Up to three of a block's requests, as its step lines. */
function steps(rows: RequestRow[]): OverviewStep[] {
  return rows.slice(0, 3).map((row) => {
    const { text, state } = row.sentOn
      ? rowStatus(row.status, row.due, row.lateDays)
      : { text: row.letterReady ? "Letter ready" : "Not started", state: row.letterReady ? ("waiting" as const) : ("none" as const) };
    return { label: row.company.name, status: text, state };
  });
}

/** "2 more due later", on the frame line of a block with more than three. */
function more(rows: RequestRow[], words: string): string | undefined {
  return rows.length > 3 ? `${rows.length - 3} more ${words}` : undefined;
}

// dr-overview-start and dr-overview: late and due soon, then the four blocks,
// worked out from today's date on each open (DR-01). Closing, and the
// reminder and complaint, arrive with chunk 31.
export function Overview() {
  const [error, setError] = useState<string | null>(null);
  const [view, setView] = useState<{ overview: DownlinkOverview; rows: RequestRow[] } | null>(null);
  const [journeyOpen, setJourneyOpen] = useState(false);

  useEffect(() => {
    void unwrap(commands.downlinkStartJourney())
      .then(() => setJourneyOpen(true))
      .catch((err) => setError(errorText(err)));
  }, []);

  usePolled(
    async () => {
      const [overview, rows] = await Promise.all([
        unwrap(commands.downlinkOverview()),
        unwrap(commands.downlinkRequests(today())),
      ]);
      return { overview, rows };
    },
    () => 5000,
    {
      onData: (next) => {
        setError(null);
        setView(next);
      },
      onError: (err) => setError(errorText(err)),
    },
    journeyOpen,
  );

  const residence = view?.overview.residence ?? null;
  const rows = view?.rows ?? [];
  const now = today();
  const next = suggest(residence, rows, now);
  const { ask, wait, follow } = blocks(rows);
  const late = lateRows(rows);
  const soon = dueSoon(rows, now);
  const requests = () => openPart(PLUGIN, "requests");
  const lead = residence?.law
    ? `Ask companies what they hold about you. ${view?.overview.companies ?? 0} companies, under the ${residence.law.name}, from ${residence.countryInSentence}.`
    : "Ask companies what they hold about you, and keep every deadline. Start with where you live.";

  return (
    <div>
      <PageHeader path={[{ label: "Downlink" }]} title="Downlink" lead={lead} />
      <StepHelp stepId="overview" title="About this plugin">
        Each block holds the requests at that stage. Downlink never sends anything for you: you send each letter and mark it
        sent. What you enter stays on this computer.
      </StepHelp>
      {(late.length > 0 || soon.length > 0) && (
        <section className={styles.soon} aria-label="Late and due soon">
          <div className={styles.soonHead}>
            <SectionLabel>Late and due soon</SectionLabel>
            <span className={styles.muted}>Today, {mediumDate(now)}</span>
          </div>
          <div className={styles.soonRows}>
            {[...late, ...soon].map((row) => (
              <div key={row.request} className={styles.soonRow}>
                <span className={styles.soonWhen}>
                  <Status state={row.lateDays ? "waiting" : "progress"}>
                    {row.lateDays ? lateLine(row.lateDays) : inDaysLine(row.due ?? now, now)}
                  </Status>
                </span>
                <span className={styles.soonWhat}>
                  <span className={styles.soonName}>{row.company.name}</span>{" "}
                  <span className={styles.secondary}>
                    · {row.asked.join(", ").toLowerCase()} · {row.lateDays ? "was due" : "due"} {shortDate(row.due ?? now)}
                  </span>
                </span>
                <button type="button" className={styles.link} onClick={requests}>
                  Open
                </button>
              </div>
            ))}
          </div>
        </section>
      )}
      <BlockGrid>
        <OverviewBlock
          title="Prepare"
          icon="prepare"
          status={residence && rows.length ? "Done" : residence ? "In progress" : NOT_STARTED}
          state={residence && rows.length ? "done" : residence ? "progress" : "none"}
          suggested={next.block === "prepare"}
          summary={
            residence?.law && residence.regulator
              ? `You live in ${residence.countryInSentence}, so the ${residence.law.name} applies and ${theName(residence.regulator.name)} takes complaints.`
              : "Say where you live, so the right law, deadlines, and regulator apply. Then pick the companies to ask."
          }
          steps={[
            { label: "Where you live", status: residenceStep(residence).note, state: residenceStep(residence).state },
            {
              label: "Companies",
              status: view?.overview.companies ? String(view.overview.companies) : "None yet",
              state: view?.overview.companies ? "done" : "none",
            },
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
          status={rows.length === 0 ? NOT_STARTED : ask.length ? `${ask.length} not sent` : "All sent"}
          state={rows.length === 0 ? "none" : ask.length ? "progress" : "done"}
          suggested={next.block === "ask"}
          summary="Choose what to ask each company, read the letter, and send it yourself."
          steps={ask.length ? steps(ask) : [{ label: "Requests", status: rows.length ? "All sent" : "Needs a company", state: rows.length ? "done" : "none" }]}
          action={
            <Button variant={next.block === "ask" ? "primary" : "quiet"} disabled={rows.length === 0} onClick={requests}>
              {next.block === "ask" ? next.action : "Open"}
            </Button>
          }
          note={rows.length === 0 ? "Needs a company first." : "Nothing is due until you send."}
        />
        <OverviewBlock
          title="Wait"
          icon="deadline"
          status={wait.length ? `${wait.length} waiting` : NOT_STARTED}
          state={wait.length ? "progress" : "none"}
          suggested={next.block === "wait"}
          summary="Each company has until its due date to answer. Mark what they do as it happens."
          steps={wait.length ? steps(wait) : [{ label: "Answers due", status: "Nothing sent yet", state: "none" }]}
          action={
            <Button variant={next.block === "wait" ? "primary" : "quiet"} disabled={wait.length === 0} onClick={requests}>
              {next.block === "wait" ? next.action : "Open"}
            </Button>
          }
          aside={more(wait, "due later")}
          note="A late company moves to Follow up."
        />
        <OverviewBlock
          title="Follow up"
          icon="followUp"
          status={follow.length ? `${follow.length} need you` : NOT_STARTED}
          state={follow.length ? "waiting" : "none"}
          suggested={next.block === "follow"}
          summary="Remind a late company, complain to the regulator, close a request, or check again months later."
          steps={[...steps(follow), { label: "Closed", status: "None", state: "none" }]}
          action={
            <Button variant={next.block === "follow" ? "primary" : "quiet"} disabled={follow.length === 0} onClick={requests}>
              {next.block === "follow" ? next.action : "Open"}
            </Button>
          }
          aside={more(follow, "need you")}
          note={follow.length ? "Open a request to see what is late or missing." : "Only when a company is late or answers badly."}
        />
      </BlockGrid>
      <ErrorLine text={error} />
    </div>
  );
}
