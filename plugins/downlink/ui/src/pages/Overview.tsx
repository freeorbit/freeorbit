import { useEffect, useState } from "react";

import {
  commands,
  errorText,
  openPart,
  partHref,
  unwrap,
  usePolled,
  type DownlinkOverview,
} from "@freeorbit/plugin-client";
import { BlockGrid, Button, ErrorLine, OverviewBlock, PageHeader } from "@freeorbit/ui-kit";

import { PLUGIN } from "../plugin.ts";
import { StepHelp } from "../StepHelp.tsx";
import { residenceStep } from "./countries.ts";

const NOT_STARTED = "Not started";

function prepareLink(label: string) {
  return (
    <a
      href={partHref(PLUGIN, "prepare")}
      onClick={(event) => {
        event.preventDefault();
        openPart(PLUGIN, "prepare");
      }}
    >
      {label}
    </a>
  );
}

// dr-overview-start. The four blocks before any request exists (DR-01).
// The counts, the late list, and the due-soon list come with the chunks that
// build requests (chunks 29 to 31). Ask, Wait, and Follow up open the
// Requests page, which arrives with chunk 29, so their buttons wait for it.
export function Overview() {
  const [error, setError] = useState<string | null>(null);
  const [view, setView] = useState<DownlinkOverview | null>(null);
  const [journeyOpen, setJourneyOpen] = useState(false);

  useEffect(() => {
    void unwrap(commands.downlinkStartJourney())
      .then(() => setJourneyOpen(true))
      .catch((err) => setError(errorText(err)));
  }, []);

  usePolled(
    () => unwrap(commands.downlinkOverview()),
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

  const residence = view?.residence ?? null;
  const companies = view?.companies ?? 0;

  return (
    <div>
      <PageHeader
        path={[{ label: "Downlink" }]}
        title="Downlink"
        lead="Ask companies what they hold about you, and keep every deadline. Start with where you live."
      />
      <StepHelp stepId="overview" title="About this plugin">
        The law gives you the right to a copy of your data, to have it deleted, to stop marketing, and to correct it.
        Downlink writes each request and keeps its dates. You send each letter yourself, and what you enter stays on
        this computer.
      </StepHelp>
      <BlockGrid>
        <OverviewBlock
          title="Prepare"
          icon="prepare"
          status={residence ? "In progress" : NOT_STARTED}
          state={residence ? "progress" : "none"}
          suggested
          summary="Say where you live, so the right law, deadlines, and regulator apply. Then pick the companies to ask."
          steps={[
            { label: "Where you live", status: residenceStep(residence).note, state: residenceStep(residence).state },
            {
              label: "Companies",
              status: companies > 0 ? `${companies} on your list` : "None yet",
              state: companies > 0 ? "done" : "none",
            },
          ]}
          action={
            <Button variant="primary" onClick={() => openPart(PLUGIN, "prepare")}>
              {residence ? "Open Prepare" : "Say where you live"}
            </Button>
          }
          note={
            residence
              ? companies > 0
                ? "You can add more companies at any time."
                : "Next, pick the companies to ask."
              : "One question. You can change it later."
          }
        />
        <OverviewBlock
          title="Ask"
          icon="request"
          status={NOT_STARTED}
          state="none"
          summary="Choose what to ask each company, read the letter, and send it yourself."
          steps={[{ label: "Requests", status: "Needs a company", state: "none" }]}
          action={<Button disabled>Open</Button>}
          note={<>Needs a company first. {prepareLink("Go to Prepare")}</>}
        />
        <OverviewBlock
          title="Wait"
          icon="deadline"
          status={NOT_STARTED}
          state="none"
          summary="Each company has a legal deadline to answer, usually one month. Mark what they do as it happens."
          steps={[{ label: "Answers due", status: "Nothing sent yet", state: "none" }]}
          action={<Button disabled>Open</Button>}
          note="Starts when you mark a letter sent."
        />
        <OverviewBlock
          title="Follow up"
          icon="followUp"
          status={NOT_STARTED}
          state="none"
          summary="Remind a late company, complain to the regulator, close a request, or check again months later."
          steps={[
            { label: "Reminders and complaints", status: "Nothing late", state: "none" },
            { label: "Closed", status: "None", state: "none" },
          ]}
          action={<Button disabled>Open</Button>}
          note="Only when a company is late or answers badly."
        />
      </BlockGrid>
      <ErrorLine text={error} />
    </div>
  );
}
