import { openPart, PartLink, type RequestRow, type Residence } from "@freeorbit/plugin-client";
import { BlockGrid, Button, linkClass, OverviewBlock } from "@freeorbit/ui-kit";

import { PLUGIN } from "../../plugin.ts";
import { residenceStep } from "../../text/countries.ts";
import { blocks, blockStatuses, blockSteps, followSteps, more, suggest, type Suggestion } from "./overviewParts.ts";
import { closedLine } from "../requests/follow/followLines.ts";
import { openRequests } from "../requests/opening.ts";
import { rowKey } from "../requests/rows.ts";

/** What every block reads: the overview's facts, and what each block holds and suggests. */
type BlockProps = {
  residence: Residence | null;
  rows: RequestRow[];
  companies: number;
  now: string;
  next: Suggestion;
  status: ReturnType<typeof blockStatuses>;
  held: ReturnType<typeof blocks>;
};

/** A regulator's name after "and", such as "the Information Commissioner's Office". */
function theName(name: string): string {
  return name.startsWith("The ") ? `the ${name.slice(4)}` : `the ${name}`;
}

/** A block's button: the suggested action on the suggested block, else Open, each on the request it names (MOD-062). */
function blockAction(block: Suggestion["block"], next: Suggestion, first: RequestRow | undefined) {
  const suggested = next.block === block;
  const row = suggested ? (next.row ?? first) : first;
  return (
    <Button variant={suggested ? "primary" : "quiet"} onClick={() => openRequests(PLUGIN, row ? rowKey(row) : null)}>
      {suggested ? next.action : "Open"}
    </Button>
  );
}

function PrepareBlock({ residence, companies, next, status }: BlockProps) {
  return (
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
  );
}

function AskBlock({ rows, next, status, held: { ask } }: BlockProps) {
  return (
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
  );
}

function WaitBlock({ next, status, held: { wait } }: BlockProps) {
  return (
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
  );
}

/** What Follow up's note says: who sends the suggested reminder or complaint, else what the block is for. */
function followNote(next: Suggestion, follow: RequestRow[]): string {
  if (next.block === "follow" && next.action.startsWith("Remind")) return "You send the reminder yourself.";
  if (next.block === "follow" && next.action.startsWith("Complain")) return "You send the complaint through the regulator's page.";
  return follow.length ? "Open a request to see what is late or missing." : "Only when a company is late or answers badly.";
}

function FollowBlock({ rows, now, next, status, held: { follow } }: BlockProps) {
  const closed = closedLine(rows);
  return (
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
      note={followNote(next, follow)}
    />
  );
}

/** The four blocks, each worked out from today's date (DR-01, DR-15). */
export function OverviewBlocks({
  residence,
  rows,
  companies,
  now,
}: Pick<BlockProps, "residence" | "rows" | "companies" | "now">) {
  const props: BlockProps = {
    residence,
    rows,
    companies,
    now,
    next: suggest(residence, rows, now),
    status: blockStatuses(residence, rows),
    held: blocks(rows),
  };
  return (
    <BlockGrid>
      <PrepareBlock {...props} />
      <AskBlock {...props} />
      <WaitBlock {...props} />
      <FollowBlock {...props} />
    </BlockGrid>
  );
}
