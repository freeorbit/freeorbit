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

  // Any change to a field clears the server's last refusal.
  const edited = (set: (value: string) => void) => (value: string) => {
    set(value);
    setRefused(null);
  };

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
        <ConnectField label="Server" value={server} placeholder="imap.example.com" onChange={edited(setServer)} />
        <ConnectField label="Sign in as" value={user} onChange={edited(setUser)} />
        <ConnectField
          label="App password"
          value={password}
          password
          placeholder="Paste the app password"
          invalid={Boolean(problem)}
          onChange={edited(setPassword)}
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
      <Approve
        host={host}
        example={example}
        why={why}
        after={after}
        disabled={!host || !typed || Boolean(problem) || busy}
      />
    </form>
  );
}

/** One labelled field of the form. */
function ConnectField({
  label,
  value,
  placeholder,
  password = false,
  invalid = false,
  onChange,
}: {
  label: string;
  value: string;
  placeholder?: string;
  password?: boolean;
  invalid?: boolean;
  onChange: (value: string) => void;
}) {
  return (
    <>
      <span className={styles.formLabel}>{label}</span>
      <TextField
        className={styles.input}
        aria-label={label}
        value={value}
        type={password ? "password" : undefined}
        spellCheck={password ? undefined : false}
        placeholder={placeholder}
        invalid={invalid}
        aria-invalid={invalid ? true : undefined}
        onChange={(event) => onChange(event.target.value)}
      />
    </>
  );
}

/** The box that names the server before anything connects. */
function Approve({
  host,
  example,
  why,
  after,
  disabled,
}: {
  host: string;
  example?: string;
  why: string;
  after: string;
  disabled: boolean;
}) {
  return (
    <Panel inner className={styles.approve}>
      <div className={styles.strong}>
        This app will connect to {host || "the server above"}
        {example}
      </div>
      <p className={styles.quiet}>{why}</p>
      <div className={styles.row}>
        <Button type="submit" variant="primary" disabled={disabled}>
          Allow and connect
        </Button>
        <span className={styles.quiet}>{after}</span>
      </div>
    </Panel>
  );
}
