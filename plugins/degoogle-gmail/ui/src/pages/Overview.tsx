import { useEffect, useState } from "react";

import { commands, unwrap } from "@dealphabet/plugin-client";
import { Button, OverviewBlock, PageHeader } from "@dealphabet/ui-kit";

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

// gm-overview. APP-09 opens here. Every part is not started; Prepare is the
// suggested next one. The blocks can still be opened.
export function Overview() {
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let gone = false;
    void unwrap(commands.gmailStartJourney()).catch((err: unknown) => {
      if (!gone) setError(err instanceof Error ? err.message : String(err));
    });
    return () => {
      gone = true;
    };
  }, []);

  return (
    <div>
      <PageHeader
        title="De-Google Gmail"
        lead="Move your Gmail to a new provider. Do the parts in any order. A part that needs another one first says so."
      />
      <div className={styles.summary}>
        <div>
          <div className={styles.summaryLabel}>Overall</div>
          <div className={styles.summaryValue}>{NOT_STARTED}. 0 of 4 parts done.</div>
          <div className={styles.track} />
        </div>
        <div className={styles.running}>
          <div className={styles.summaryLabel}>Running</div>
          <div className={styles.summaryValue}>Nothing running</div>
        </div>
      </div>
      <div className={styles.grid}>
        <OverviewBlock
          title="Prepare"
          status={NOT_STARTED}
          suggested
          summary="Connect Gmail read-only, see the size of the job, pick a provider, and set up the new account."
          steps={[
            { label: "Connect Gmail read-only", status: NOT_STARTED },
            { label: "See the size of the job", status: NOT_STARTED },
            { label: "Choose a provider", status: NOT_STARTED },
            { label: "Set up the new account", status: NOT_STARTED },
          ]}
          action={
            <Button variant="primary" onClick={() => openPart("prepare")}>
              Start Prepare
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
            { label: "Scan for services", status: NOT_STARTED },
            { label: "Change the email on each service", status: NOT_STARTED },
            { label: "Tell your contacts", status: NOT_STARTED },
          ]}
          action={<Button onClick={() => openPart("accounts")}>Open</Button>}
          note={<>Needs Gmail connected. {partLink("prepare", "Connect in Prepare")}</>}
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
