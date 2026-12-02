import type { ReactNode } from "react";

import { commands, percent, unwrap, type PrepareStatus } from "@freeorbit/plugin-client";
import { Button, ErrorLine, GroupBox, grouped, Icon, Inset, Pill, SectionLabel, Table } from "@freeorbit/ui-kit";

import { ConnectForm } from "../../parts/ConnectForm.tsx";
import { StepHelp } from "../../parts/StepHelp.tsx";
import { archiveLine } from "../../text/format.ts";
import type { BringActions } from "./BringTakeout.tsx";
import styles from "./BringMail.module.css";

const GMAIL_SERVER = "imap.gmail.com";
const APP_PASSWORDS = "https://myaccount.google.com/apppasswords";

// gm-prepare-imap, gm-prepare-imap-refused, gm-prepare-imap-connected
// (GM-26, GM-01). The first step offers a Takeout archive or Gmail over
// IMAP, which carries the Advanced tag (APP-19). While Gmail is the mail source, an archive brings in only
// contacts, calendars, and filters.
export function BringMail({
  status,
  busy,
  takeout,
  onStatus,
  actions,
  run,
}: {
  status: PrepareStatus;
  busy: boolean;
  /** The Takeout archive part, as Prepare draws it. */
  takeout: ReactNode;
  onStatus: (next: PrepareStatus) => void;
  /** The archive's actions, the same Bring takes (MOD-262). */
  actions: BringActions;
  run: (action: () => Promise<void>) => Promise<unknown>;
}) {
  const gmail = status.gmail;

  async function connect(host: string, port: number, user: string, password: string): Promise<string | null> {
    let problem: string | null = null;
    await run(async () => {
      const result = await unwrap(commands.uplinkImapConnect(host, port, user, password));
      problem = result.problem ?? null;
      onStatus(result.status);
    });
    return problem;
  }

  const form = (
    <ConnectForm
      server={gmail.server ?? GMAIL_SERVER}
      user={gmail.user ?? ""}
      appPasswordPage={APP_PASSWORDS}
      site="Google"
      example=", read-only"
      why="It opens every folder read-only, so nothing in Gmail can change. The password is kept in this computer's keychain and is not shown again. It connects to no other server for Gmail."
      after="Signing in checks the password and counts the folders."
      busy={busy}
      onConnect={connect}
    />
  );

  return (
    <div>
      <div className={styles.head}>
        <h2 className={styles.title}>Bring in your mail</h2>
        {status.mailFromGmail ? (
          gmail.connected ? (
            <Pill tone="done">Connected</Pill>
          ) : (
            <Pill tone="waiting">Disconnected</Pill>
          )
        ) : (
          <Pill tone={status.phase === "ready" ? "done" : "none"}>
            {status.phase === "ready" ? "Done" : "Not started"}
          </Pill>
        )}
      </div>
      <StepHelp stepId="prepare.connect" title="About bringing in your mail">
        The app reads your messages, contacts, and calendars to measure them, find the services tied to your mail, and
        copy them. Over IMAP it reads messages only. Either way it is read-only: nothing in Gmail is changed, moved, or
        deleted.
      </StepHelp>

      {!status.mailFromGmail && (
        <div className={styles.boxes}>
          <GroupBox title="From a Takeout archive" icon="archive">
            {takeout}
          </GroupBox>
          <GroupBox title="Or connect to Gmail with IMAP" icon="mail" tag={<Pill>Advanced</Pill>}>
            <p className={styles.intro}>
              Reads Gmail live with an app password, which you make in your Google account. Mail only: contacts and
              calendars still need a Takeout, or can be skipped.
            </p>
            {form}
          </GroupBox>
        </div>
      )}

      {status.mailFromGmail && (
        <div className={styles.boxes}>
          <GroupBox
            title="Gmail over IMAP"
            icon="mail"
            tag={
              gmail.connected ? (
                <Pill tone="done">Connected, read-only</Pill>
              ) : (
                <Pill tone="waiting">Disconnected</Pill>
              )
            }
          >
            {gmail.connected ? (
              <Connected status={status} busy={busy} onStatus={onStatus} run={run} />
            ) : (
              <>
                <p className={styles.intro}>
                  Disconnected. What was read, scanned, or copied stays. Connect again to scan or copy more.
                </p>
                {form}
              </>
            )}
          </GroupBox>
          <GroupBox title="A Takeout archive, for contacts and calendars" icon="archive">
            <Extras status={status} busy={busy} onChoose={actions.onChoose} onRead={actions.onRead} onForget={actions.onForget} />
          </GroupBox>
          <Inset className={styles.after}>
            <SectionLabel className={styles.afterLabel}>After this step</SectionLabel>
            <p className={styles.quiet}>
              The size of the job, the Accounts scan, and copying mail on Move read from Gmail. Contacts and calendars
              are not in IMAP: bring in a Takeout for them, or skip them on Move.
            </p>
          </Inset>
        </div>
      )}
    </div>
  );
}

// The connected account: the read's progress, the folders and their live
// counts, Count again, and Disconnect.
function Connected({
  status,
  busy,
  onStatus,
  run,
}: {
  status: PrepareStatus;
  busy: boolean;
  onStatus: (next: PrepareStatus) => void;
  run: (action: () => Promise<void>) => Promise<unknown>;
}) {
  const gmail = status.gmail;
  return (
    <>
      <p className={styles.intro}>
        Signed in as {gmail.user} at {gmail.server}. The app password is in this computer's keychain.
      </p>
      {status.phase === "running" && (
        <p role="status" className={styles.quiet}>
          {status.total > 0 ? `Reading Gmail… ${percent(status.done, status.total)}` : "Reading Gmail…"}
        </p>
      )}
      {status.phase === "failed" && (
        <p role="alert" className={styles.problem}>
          {status.message}
        </p>
      )}
      <Table className={styles.folders}>
        <thead>
          <tr>
            <th>Folder</th>
            <th>Messages</th>
          </tr>
        </thead>
        <tbody>
          {gmail.folders.map((folder) => (
            <tr key={folder.name}>
              <td>{folder.name}</td>
              <td>{grouped(folder.count)}</td>
            </tr>
          ))}
        </tbody>
      </Table>
      <div className={styles.row}>
        <Button
          disabled={busy}
          onClick={() =>
            void run(async () => {
              const result = await unwrap(commands.uplinkImapRecount());
              onStatus(result.status);
              if (result.problem) throw new Error(result.problem);
            })
          }
        >
          <Icon name="retry" size="small" />
          Count again
        </Button>
        <Button size="small"
          disabled={busy}
          onClick={() => void run(async () => onStatus(await unwrap(commands.uplinkImapDisconnect())))}
        >
          Disconnect
        </Button>
        <span className={styles.quiet}>Disconnecting forgets the app password. What was already scanned or copied stays.</span>
      </div>
    </>
  );
}

// The archive beside Gmail: contacts, calendars, and filters only.
function Extras({
  status,
  busy,
  onChoose,
  onRead,
  onForget,
}: {
  status: PrepareStatus;
  busy: boolean;
  onChoose: () => void;
  onRead: () => void;
  onForget: () => void;
}) {
  const extras = status.extras;
  if (!extras) {
    return (
      <>
        <p className={styles.intro}>Your mail comes from Gmail. A Takeout archive adds your contacts and calendars.</p>
        <div className={styles.row}>
          <Button onClick={onChoose} disabled={busy}>
            Choose the archive
          </Button>
        </div>
      </>
    );
  }
  return (
    <>
      <p className={styles.intro}>{archiveLine(status)}</p>
      {extras === "running" && (
        <p role="status" className={styles.quiet}>
          Reading contacts and calendars…
        </p>
      )}
      {extras === "ready" && <p className={styles.quiet}>Contacts and calendars are read. The mail still comes from Gmail.</p>}
      <ErrorLine text={extras === "failed" ? status.extrasProblem : null} />
      <div className={styles.row}>
        {(extras === "noted" || extras === "failed" || extras === "paused") && (
          <Button variant="primary" onClick={onRead} disabled={busy}>
            Read this archive
          </Button>
        )}
        <Button onClick={onForget} disabled={busy}>
          Forget this archive
        </Button>
      </div>
    </>
  );
}
