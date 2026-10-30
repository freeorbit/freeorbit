import { useState } from "react";

import {
  commands,
  openWebAddress,
  unwrap,
  type CopyFolder,
  type CopyView,
  type MoveProvider,
  type MoveView,
} from "@dealphabet/plugin-client";
import { Button, Icon, Pill } from "@dealphabet/ui-kit";

import { StepHelp } from "../StepHelp.tsx";
import { percent } from "../format.ts";
import styles from "./MoveSteps.module.css";

const PLUGIN = "degoogle-gmail";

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
  const started = ticked.some((f) => f.state !== "pending");
  const help = copy.connected
    ? `Mail is copied into ${address} and nothing in Gmail changes. You can leave this page while it copies. A message with more than one folder is copied into each ticked folder, as Gmail shows it.`
    : `This app signs in to your ${site} mailbox and copies your mail into it. ${site} may want an app password for this, which you make in ${site}'s settings. The password is kept in this computer's keychain. Nothing in Gmail changes.`;
  const pill = copy.running
    ? "Copying"
    : copy.paused
      ? "Paused"
      : ticked.some((f) => f.state === "failed")
        ? "1 folder failed"
        : ticked.length > 0 && ticked.every((f) => f.state === "copied")
          ? "Done"
          : copy.connected
            ? "Ready"
            : "Not started";

  return (
    <div className={styles.pane}>
      <div className={styles.head}>
        <h2 className={styles.title}>Mail</h2>
        <Pill
          tone={
            pill === "Done"
              ? "done"
              : pill === "Copying"
                ? "progress"
                : pill === "Ready" || pill === "Paused"
                  ? "waiting"
                  : pill === "Not started"
                    ? "none"
                    : "failed"
          }
        >
          {pill === "1 folder failed" ? failedLabel(ticked) : pill}
        </Pill>
        {copy.connected && !copy.running && (
          <span className={styles.connected}>
            Connected as {copy.user} ·{" "}
            <button
              type="button"
              className={styles.inlineLink}
              onClick={() => void run(() => unwrap(commands.gmailCopyDisconnect()))}
              disabled={busy}
            >
              Change
            </button>
          </span>
        )}
        {copy.running && (
          <span className={styles.headAction}>
            <Button onClick={() => void run(async () => (await unwrap(commands.pauseJobs(PLUGIN)), unwrap(commands.gmailMoveState())))}>
              Pause
            </Button>
          </span>
        )}
      </div>
      <StepHelp stepId="move.copy" title={`About copying mail to ${site}`}>
        {help}
      </StepHelp>
      {!copy.connected ? (
        <Connect provider={provider} address={address} busy={busy} run={run} />
      ) : !started ? (
        <Ready copy={copy} site={site} busy={busy} run={run} />
      ) : (
        <Progress copy={copy} address={address} busy={busy} run={run} />
      )}
    </div>
  );
}

function failedLabel(ticked: CopyFolder[]) {
  const n = ticked.filter((f) => f.state === "failed").length;
  return n === 1 ? "1 folder failed" : `${n} folders failed`;
}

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
  const [server, setServer] = useState(provider.imapHost ?? "");
  const [user, setUser] = useState(address);
  const [password, setPassword] = useState("");
  const [refused, setRefused] = useState<string | null>(null);
  const site = provider.siteName;
  const { host, port } = splitServer(server);

  async function connect() {
    await run(async () => {
      const result = await unwrap(commands.gmailCopyConnect(host, port, user, password));
      setRefused(result.refused ?? null);
      return result.view;
    });
  }

  return (
    <form
      onSubmit={(event) => {
        event.preventDefault();
        if (host && password && !refused && !busy) void connect();
      }}
    >
      <div className={styles.label}>Connect to your new mailbox</div>
      <div className={styles.form}>
        <span className={styles.formLabel}>Server</span>
        <input
          className={styles.input}
          aria-label="Server"
          value={server}
          spellCheck={false}
          placeholder="imap.example.com"
          onChange={(event) => {
            setServer(event.target.value);
            setRefused(null);
          }}
        />
        <span className={styles.formLabel}>Sign in as</span>
        <input
          className={styles.input}
          aria-label="Sign in as"
          value={user}
          spellCheck={false}
          onChange={(event) => {
            setUser(event.target.value);
            setRefused(null);
          }}
        />
        <span className={styles.formLabel}>App password</span>
        <input
          className={refused ? `${styles.input} ${styles.refused}` : styles.input}
          aria-label="App password"
          type="password"
          value={password}
          placeholder="Paste the app password"
          aria-invalid={refused ? true : undefined}
          onChange={(event) => {
            setPassword(event.target.value);
            setRefused(null);
          }}
        />
        {refused && (
          <p className={`${styles.refusedLine} ${styles.formWide}`} role="alert">
            <span className={styles.mark} aria-hidden="true">
              !
            </span>
            {refused}
          </p>
        )}
        {provider.appPasswordPage && (
          <div className={styles.formWide}>
            <button
              type="button"
              className={styles.link}
              title={provider.appPasswordPage}
              onClick={() => void openWebAddress(provider.appPasswordPage!)}
            >
              Make an app password at {site}
              <Icon name="external" />
            </button>
          </div>
        )}
      </div>
      <div className={styles.approve}>
        <div className={styles.strong}>This app will connect to {host || "the server above"}</div>
        <p className={styles.quiet}>
          To copy mail into your new mailbox and read forwarded mail. It connects to no other server for this. You can
          change the server later, and it asks again.
        </p>
        <div className={styles.row}>
          <Button type="submit" variant="primary" disabled={!host || !password || Boolean(refused) || busy}>
            Allow and connect
          </Button>
          <span className={styles.quiet}>Signing in checks the password. Nothing is copied yet.</span>
        </div>
      </div>
    </form>
  );
}

/** `imap.example.com` or `host:port`. A loopback test server is plain IMAP on 3143. */
function splitServer(text: string): { host: string; port: number } {
  const trimmed = text.trim();
  const match = /^(.*?):(\d{1,5})$/.exec(trimmed);
  if (match?.[1] && match[2] && !match[1].includes(":")) return { host: match[1], port: Number(match[2]) };
  const loopback = trimmed === "localhost" || trimmed === "127.0.0.1";
  return { host: trimmed, port: loopback ? 3143 : 993 };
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
      <div className={styles.label}>Folders to copy</div>
      <div className={styles.choices}>
        <div className={`${styles.choice} ${styles.choiceHead}`}>
          <span />
          <span>Folder</span>
          <span>Messages</span>
          <span>Goes to</span>
        </div>
        {copy.folders.map((folder) => (
          <label key={folder.name} className={folder.included ? styles.choice : `${styles.choice} ${styles.off}`}>
            <input
              type="checkbox"
              checked={folder.included}
              disabled={busy}
              onChange={() =>
                void run(() => unwrap(commands.gmailMoveChoose("folder", folder.name, !folder.included)))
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
        {copy.copies.toLocaleString()} copies into {ticked.length} {ticked.length === 1 ? "folder" : "folders"}.
        It keeps going if you leave.
      </div>
      <div className={styles.row}>
        <Button
          variant="primary"
          disabled={busy || ticked.length === 0}
          onClick={() => void run(() => unwrap(commands.gmailCopyStart()))}
        >
          Start copying
        </Button>
      </div>
    </>
  );
}

function destination(folder: CopyFolder) {
  if (!folder.destination) return "";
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
  return (
    <>
      <p className={styles.lead}>
        {copy.running ? "Copying" : "Copied"} {ticked.length} {ticked.length === 1 ? "folder" : "folders"} to {address}.
      </p>
      <div className={styles.progressBox}>
        <div className={styles.progressHead}>
          <span className={styles.strong}>
            {copied.toLocaleString()} of {copy.copies.toLocaleString()} copies
          </span>
          {copy.running && <span className={styles.done}>{percent(copy.done, total)}</span>}
        </div>
        <div className={styles.track}>
          <span style={{ width: `${Math.min(100, copy.copies ? (copied / copy.copies) * 100 : 0)}%` }} />
        </div>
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
            <span className={folder.state === "copied" ? styles.same : undefined}>{status(folder)}</span>
            <span>
              {folder.state === "failed" && (
                <Button disabled={busy || copy.running} onClick={() => void run(() => unwrap(commands.gmailCopyStart()))}>
                  Retry
                </Button>
              )}
              {!folder.included && folder.state !== "copied" && (
                <Button
                  disabled={busy || copy.running}
                  onClick={() => void run(() => unwrap(commands.gmailMoveChoose("folder", folder.name, true)))}
                >
                  Include
                </Button>
              )}
            </span>
          </div>
        ))}
      </div>
      {copy.paused && (
        <div className={styles.row}>
          <Button
            variant="primary"
            disabled={busy}
            onClick={() =>
              void run(async () => (await unwrap(commands.resumeJobs(PLUGIN)), unwrap(commands.gmailMoveState())))
            }
          >
            Resume
          </Button>
        </div>
      )}
      {!copy.running && !copy.paused && !failed && ticked.some((f) => f.state === "pending") && (
        <div className={styles.row}>
          <Button variant="primary" disabled={busy} onClick={() => void run(() => unwrap(commands.gmailCopyStart()))}>
            Copy the rest
          </Button>
        </div>
      )}
      <p className={styles.footnote}>Folders that finished stay copied if another one fails.</p>
    </>
  );
}

function status(folder: CopyFolder) {
  switch (folder.state) {
    case "copied":
      return folder.turnedAway > 0 ? `Copied. ${folder.message}` : "Copied";
    case "copying":
      return `Copying, ${folder.copied.toLocaleString()} so far`;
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
            <td className={copyResult(folder, site) === "Same." ? styles.same : undefined}>{copyResult(folder, site)}</td>
          </tr>
        ))}
    </>
  );
}

export function copyResult(folder: CopyFolder, site: string) {
  if (folder.state !== "copied") return "Not copied yet.";
  if (folder.counted === null || folder.counted === undefined) return "Count again to check.";
  const diff = folder.counted - folder.count;
  if (diff === 0) return "Same.";
  const text = `${Math.abs(diff).toLocaleString()} ${diff < 0 ? "fewer" : "more"} at ${site}.`;
  return folder.accepted ? `${text} Accepted.` : text;
}
