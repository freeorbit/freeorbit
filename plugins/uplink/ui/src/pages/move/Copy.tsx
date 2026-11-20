import {
  commands,
  percent,
  unwrap,
  type CopyFolder,
  type CopyView,
  type MoveProvider,
  type MoveView,
} from "@freeorbit/plugin-client";
import { Button, Checkbox, counted, Icon, Pill, Progress as ProgressBar, Status } from "@freeorbit/ui-kit";

import { PLUGIN } from "../../plugin.ts";
import { ConnectForm } from "../../parts/ConnectForm.tsx";
import { StepHelp } from "../../parts/StepHelp.tsx";
import { copyMatches, copyPill, copyResult, leadLine } from "./moveNotes.ts";
import styles from "./MoveSteps.module.css";

// gm-move-connect, gm-move-connect-refused, gm-move-imap-ready, gm-move
// (GM-07). This app copies mail into the new mailbox over IMAP.
export function CopyMail({
  copy,
  provider,
  address,
  busy,
  run,
}: {
  copy: CopyView;
  provider: MoveProvider;
  address: string;
  busy: boolean;
  run: (action: () => Promise<MoveView>) => Promise<void>;
}) {
  const site = provider.siteName;
  const ticked = copy.folders.filter((f) => f.included);
  // A copy that is running has started, even before its first folder moves.
  const started = copy.phase === "running" || ticked.some((f) => f.state !== "pending");
  const help = copy.connected
    ? `Mail is copied into ${address} and nothing in Gmail changes. You can leave this page while it copies. A message with more than one folder is copied into each ticked folder, as Gmail shows it.`
    : `This app signs in to your ${site} mailbox and copies your mail into it. ${site} may want an app password for this, which you make in ${site}'s settings. The password is kept in this computer's keychain. Nothing in Gmail changes.`;
  const pill = copyPill(copy);

  return (
    <div className={styles.pane}>
      <div className={styles.head}>
        <h2 className={styles.title}>Mail</h2>
        <Pill tone={pill.tone}>{pill.label}</Pill>
        {copy.connected && copy.phase !== "running" && (
          <span className={styles.connected}>
            Connected as {copy.user} ·{" "}
            <Button variant="text" size="small" inline
              onClick={() => void run(() => unwrap(commands.uplinkCopyDisconnect()))}
              disabled={busy}
            >
              Change
            </Button>
          </span>
        )}
        {copy.phase === "running" && (
          <span className={styles.headAction}>
            <Button onClick={() => void run(async () => (await unwrap(commands.pauseJobs(PLUGIN)), unwrap(commands.uplinkMoveState())))}>
              <Icon name="pause" size="small" />
              Pause
            </Button>
          </span>
        )}
      </div>
      <StepHelp stepId="move.copy" title={`About copying mail to ${site}`}>
        {help}
      </StepHelp>
      {!copy.connected && started ? (
        <>
          <Progress copy={copy} address={address} busy={busy} run={run} />
          <p className={styles.lead}>Connect again to copy what is missing. Folders already copied are kept.</p>
          <Connect provider={provider} address={address} busy={busy} run={run} />
        </>
      ) : !copy.connected ? (
        <Connect provider={provider} address={address} busy={busy} run={run} />
      ) : !started ? (
        <Ready copy={copy} site={site} busy={busy} run={run} />
      ) : (
        <Progress copy={copy} address={address} busy={busy} run={run} />
      )}
    </div>
  );
}

// gm-move-connect, gm-move-connect-refused: sign in to the new mailbox.
function Connect({
  provider,
  address,
  busy,
  run,
}: {
  provider: MoveProvider;
  address: string;
  busy: boolean;
  run: (action: () => Promise<MoveView>) => Promise<void>;
}) {
  return (
    <ConnectForm
      label="Connect to your new mailbox"
      server={provider.imapHost ?? ""}
      user={address}
      appPasswordPage={provider.appPasswordPage ?? null}
      site={provider.siteName}
      why="To copy mail into your new mailbox and read forwarded mail. It connects to no other server for this. You can change the server later, and it asks again."
      after="Signing in checks the password. Nothing is copied yet."
      busy={busy}
      onConnect={async (host, port, user, password) => {
        let refused: string | null = null;
        await run(async () => {
          const result = await unwrap(commands.uplinkCopyConnect(host, port, user, password));
          refused = result.refused ?? null;
          return result.view;
        });
        return refused;
      }}
    />
  );
}

function Ready({
  copy,
  site,
  busy,
  run,
}: {
  copy: CopyView;
  site: string;
  busy: boolean;
  run: (action: () => Promise<MoveView>) => Promise<void>;
}) {
  const ticked = copy.folders.filter((f) => f.included);
  return (
    <>
      <div className={styles.labelRow}>
        <div className={styles.label}>Folders to copy</div>
        {/* Select all leaves Spam and the bin as they are (D-GM-142). */}
        <span className={styles.pickAll}>
          <Button variant="text" size="small" disabled={busy} onClick={() => void run(() => unwrap(commands.uplinkMoveChooseAll(true)))}>
            Select all
          </Button>
          <span className={styles.faint} aria-hidden>
            ·
          </span>
          <Button variant="text" size="small" disabled={busy} onClick={() => void run(() => unwrap(commands.uplinkMoveChooseAll(false)))}>
            Deselect all
          </Button>
        </span>
      </div>
      <div className={styles.choices}>
        <div className={`${styles.choice} ${styles.choiceHead}`}>
          <span />
          <span>Folder</span>
          <span>Messages</span>
          <span>Goes to</span>
        </div>
        {copy.folders.map((folder) => (
          <label key={folder.name} className={folder.included ? styles.choice : `${styles.choice} ${styles.off}`}>
            <Checkbox
              checked={folder.included}
              disabled={busy}
              onChange={() =>
                void run(() => unwrap(commands.uplinkMoveChoose("folder", folder.name, !folder.included)))
              }
            />
            <span className={styles.choiceName}>{folder.name}</span>
            <span>{folder.count.toLocaleString()}</span>
            <span>{folder.included ? destination(folder) : "Left out"}</span>
          </label>
        ))}
      </div>
      <p className={styles.quiet}>
        A folder that already exists at {site} gets the mail added. Nothing there is deleted or replaced.
      </p>
      <div className={styles.total}>
        {counted(copy.copies, "copy", "copies")} into {counted(ticked.length, "folder", "folders")}.
        It keeps going if you leave.
      </div>
      <div className={styles.row}>
        <Button
          variant="primary"
          disabled={busy || ticked.length === 0}
          onClick={() => void run(() => unwrap(commands.uplinkCopyStart()))}
        >
          Start copying
        </Button>
      </div>
    </>
  );
}

function destination(folder: CopyFolder) {
  // A folder found after the sign-in gets its place when the copy starts (37n).
  if (!folder.destination) return "Worked out when copying starts";
  const name = folder.destination === "INBOX" ? "Inbox" : folder.destination;
  return folder.newFolder ? `→ ${name}, new` : `→ ${name}`;
}

function Progress({
  copy,
  address,
  busy,
  run,
}: {
  copy: CopyView;
  address: string;
  busy: boolean;
  run: (action: () => Promise<MoveView>) => Promise<void>;
}) {
  const ticked = copy.folders.filter((f) => f.included);
  const copied = ticked.reduce((sum, f) => sum + f.copied, 0);
  const total = copy.total || copy.copies;
  const failed = ticked.some((f) => f.state === "failed");
  // Retrying needs the sign-in. Before it, the table only shows what is left.
  const idle = busy || copy.phase === "running" || !copy.connected;
  return (
    <>
      <p className={styles.lead}>{leadLine(copy.phase, ticked, address)}</p>
      <div className={styles.progressBox}>
        <div className={styles.progressHead}>
          <span className={styles.strong}>
            {copied.toLocaleString()} of {copy.copies.toLocaleString()} copies
          </span>
          {copy.phase === "running" && <span className={styles.done}>{percent(copy.done, total)}</span>}
        </div>
        <ProgressBar className={styles.track} label="Copied so far" value={copied} max={copy.copies} tone="progress" />
      </div>
      <div className={styles.folderRows}>
        <div className={`${styles.folderRow} ${styles.choiceHead}`}>
          <span>Folder</span>
          <span>Messages</span>
          <span>Status</span>
          <span />
        </div>
        {copy.folders.map((folder) => (
          <div key={folder.name} className={folder.included ? styles.folderRow : `${styles.folderRow} ${styles.off}`}>
            <span className={styles.choiceName}>{folder.name}</span>
            <span>{folder.count.toLocaleString()}</span>
            {folder.state === "copied" ? (
              <Status state="done">{status(folder, copy.phase === "paused")}</Status>
            ) : (
              <span>{status(folder, copy.phase === "paused")}</span>
            )}
            <span>
              {folder.state === "failed" && (
                <Button disabled={idle} onClick={() => void run(() => unwrap(commands.uplinkCopyStart()))}>
                  Retry
                </Button>
              )}
              {!folder.included && folder.state !== "copied" && (
                <Button size="small"
                  disabled={idle}
                  onClick={() => void run(() => unwrap(commands.uplinkMoveChoose("folder", folder.name, true)))}
                >
                  Include
                </Button>
              )}
            </span>
          </div>
        ))}
      </div>
      {copy.phase === "paused" && (
        <div className={styles.row}>
          <Button
            variant="primary"
            disabled={busy || !copy.connected}
            onClick={() =>
              void run(async () => (await unwrap(commands.resumeJobs(PLUGIN)), unwrap(commands.uplinkMoveState())))
            }
          >
            Resume
          </Button>
        </div>
      )}
      {copy.connected && copy.phase !== "running" && copy.phase !== "paused" && !failed && ticked.some((f) => f.state === "pending") && (
        <div className={styles.row}>
          <Button variant="primary" disabled={busy} onClick={() => void run(() => unwrap(commands.uplinkCopyStart()))}>
            Copy the rest
          </Button>
        </div>
      )}
      <p className={styles.footnote}>Folders that finished stay copied if another one fails.</p>
    </>
  );
}

function status(folder: CopyFolder, paused: boolean) {
  switch (folder.state) {
    case "copied":
      return folder.turnedAway > 0 ? `Copied. ${folder.message}` : "Copied";
    case "copying":
      return `${paused ? "Paused" : "Copying"}, ${folder.copied.toLocaleString()} so far`;
    case "failed":
      return `Failed. ${folder.message}`;
    case "left-out":
      return "Left out. Not copied.";
    default:
      return "Waiting";
  }
}

/** The check rows for copied folders, counted on the new side (GM-10). */
export function CopyCheckRows({ copy, site }: { copy: CopyView; site: string }) {
  return (
    <>
      {copy.folders
        .filter((folder) => folder.included)
        .map((folder) => (
          <tr key={folder.name}>
            <td className={styles.strong}>{folder.name}</td>
            <td>{folder.count.toLocaleString()}</td>
            <td>{folder.counted === null || folder.counted === undefined ? "Not counted" : folder.counted.toLocaleString()}</td>
            <td>{copyMatches(folder) ? <Status state="done">{copyResult(folder, site)}</Status> : copyResult(folder, site)}</td>
          </tr>
        ))}
    </>
  );
}

