import { useState } from "react";

import { openWebAddress } from "@freeorbit/plugin-client";
import { Button, Icon, Panel, TextField } from "@freeorbit/ui-kit";

import { appPassword, NO_APP_PASSWORD, splitServer } from "../text/format.ts";
import styles from "./ConnectForm.module.css";

/**
 * Sign in to a mail server with an app password: the server, the sign-in,
 * the password, a link to make one, and a box that names the server before
 * anything connects. Used for the new mailbox (GM-07) and Gmail (GM-26).
 * `onConnect` returns the line to show when the server refused, or null.
 */
export function ConnectForm({
  label,
  server: firstServer,
  user: firstUser,
  appPasswordPage,
  site,
  example,
  why,
  after,
  busy,
  onConnect,
}: {
  /** The small label above the fields, when the form has no box of its own. */
  label?: string;
  server: string;
  user: string;
  appPasswordPage: string | null;
  /** Who makes the app password, as in "Make an app password at Fastmail". */
  site: string;
  /** What the approval box says after the server's name, such as ", read-only". */
  example?: string;
  why: string;
  after: string;
  busy: boolean;
  onConnect: (host: string, port: number, user: string, password: string) => Promise<string | null>;
}) {
  const [server, setServer] = useState(firstServer);
  const [user, setUser] = useState(firstUser);
  const [password, setPassword] = useState("");
  const [refused, setRefused] = useState<string | null>(null);
  const { host, port } = splitServer(server);
  // Google shows an app password in groups, so all white space goes, and
  // nothing left is refused before connecting (GM-26.9, GM-26.10).
  const typed = appPassword(password);
  const problem = refused ?? (password && !typed ? NO_APP_PASSWORD : null);

  async function connect() {
    setRefused(await onConnect(host, port, user, typed));
  }

  return (
    <form
      onSubmit={(event) => {
        event.preventDefault();
        if (host && typed && !refused && !busy) void connect();
      }}
    >
      {label && <div className={styles.label}>{label}</div>}
      <div className={styles.form}>
        <span className={styles.formLabel}>Server</span>
        <TextField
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
        <TextField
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
        <TextField
          className={styles.input}
          invalid={Boolean(problem)}
          aria-label="App password"
          type="password"
          value={password}
          placeholder="Paste the app password"
          aria-invalid={problem ? true : undefined}
          onChange={(event) => {
            setPassword(event.target.value);
            setRefused(null);
          }}
        />
        {problem && (
          <p className={`${styles.refusedLine} ${styles.formWide}`} role="alert">
            <span className={styles.mark} aria-hidden="true">
              !
            </span>
            {problem}
          </p>
        )}
        {appPasswordPage && (
          <div className={styles.formWide}>
            <Button
              size="small"
              title={appPasswordPage}
              onClick={() => void openWebAddress(appPasswordPage)}
            >
              Make an app password at {site}
              <Icon name="external" size="small" />
            </Button>
          </div>
        )}
      </div>
      <Panel inner className={styles.approve}>
        <div className={styles.strong}>
          This app will connect to {host || "the server above"}
          {example}
        </div>
        <p className={styles.quiet}>{why}</p>
        <div className={styles.row}>
          <Button type="submit" variant="primary" disabled={!host || !typed || Boolean(problem) || busy}>
            Allow and connect
          </Button>
          <span className={styles.quiet}>{after}</span>
        </div>
      </Panel>
    </form>
  );
}
