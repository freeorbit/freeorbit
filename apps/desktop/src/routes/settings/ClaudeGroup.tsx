import { useCallback, useEffect, useState } from "react";

import { commands, errorText, unwrap, useAction, type ClaudeState, type MonthSpend } from "@freeorbit/plugin-client";
import { Button, ConfirmDialog, ErrorLine, FormRow, GroupBox, Inset, Pill, Status, TextField } from "@freeorbit/ui-kit";

import styles from "./Settings.module.css";
import own from "./ClaudeGroup.module.css";

/** "November" from "2026-11", in the user's language. */
function monthName(month: string): string {
  const [year = 1970, number = 1] = month.split("-").map(Number);
  return new Date(year, number - 1, 1).toLocaleString(undefined, { month: "long" });
}

function dollars(cents: number): string {
  return `$${(cents / 100).toFixed(2)}`;
}

/** The spend line's note: where the numbers come from, and any estimate in them. */
function spendNote(shown: MonthSpend[], removed: boolean): string {
  const estimate = shown.find((month) => month.estimatedCents > 0);
  const parts = [removed ? "Kept after the key was removed." : "Counted from Claude's replies, in your local months."];
  if (estimate) {
    parts.push(`${dollars(estimate.estimatedCents)} of ${monthName(estimate.month)} is an estimate, for a reply that was cut off.`);
  }
  parts.push("Your Claude console holds the true bill.");
  return parts.join(" ");
}

// app-settings-ai-claude, app-settings-ai-claude-setup, app-confirm-claude, and
// app-confirm-claude-refused. APP-44: Claude is the one named cloud model. Its
// key goes to the keychain and never comes back; removing it keeps the spend.
export function ClaudeGroup() {
  const [state, setState] = useState<ClaudeState | null>(null);
  const [key, setKey] = useState("");
  const [asking, setAsking] = useState(false);
  const { busy, error, setError, run } = useAction();

  const load = useCallback(() => {
    unwrap(commands.claudeState()).then(setState, (err: unknown) => setError(errorText(err)));
  }, [setError]);
  useEffect(load, [load]);

  const connect = () =>
    void run(async () => {
      setState(await unwrap(commands.connectClaude(key)));
      setKey("");
      setAsking(false);
    });

  const remove = () => void run(async () => setState(await unwrap(commands.removeClaudeKey())));

  const shown = state?.spend.slice(0, 2) ?? [];
  const spendRow = (removed: boolean) =>
    shown.length > 0 && (
      <FormRow label="Spent here" note={spendNote(shown, removed)}>
        <div className={styles.buttons}>
          {shown.map((month, index) => (
            <span key={month.month} className={index === 0 ? own.current : own.earlier}>
              {monthName(month.month)} {dollars(month.cents)}
            </span>
          ))}
        </div>
      </FormRow>
    );

  if (!state) {
    return (
      <GroupBox title="Claude (Anthropic)" icon="assistant">
        <ErrorLine text={error} />
      </GroupBox>
    );
  }

  if (state.connected) {
    return (
      <GroupBox title="Claude (Anthropic)" icon="assistant" tag={<Status state="done">Connected</Status>}>
        <FormRow label="Model" note="One fixed model. It is in the Model list above and in each plugin's assistant panel.">
          <span className={styles.plainValue}>Claude Sonnet 5.5</span>
        </FormRow>
        <FormRow label="API key" note="Never shown again. Removing it leaves every plugin's data, and the guides already found, as they were.">
          <div className={styles.buttons}>
            <Status state="done">Saved in your keychain</Status>
            <Button disabled={busy} onClick={remove} aria-label="Remove Claude key">
              Remove
            </Button>
          </div>
        </FormRow>
        <FormRow
          label="Web tools"
          note="Only a plugin's own buttons use them, such as Uplink's Guides tab, never chat. Claude picks the searches and pages. Each plugin's choice is on its page in the Catalog."
        >
          <span className={styles.plainValue}>Search the web and read pages, at Anthropic</span>
        </FormRow>
        {spendRow(false)}
        <ErrorLine text={error} />
      </GroupBox>
    );
  }

  return (
    <GroupBox title="Claude (Anthropic)" icon="assistant" tag={<Pill>Advanced</Pill>}>
      <FormRow
        label="API key"
        note="From your Claude console. A Claude subscription is not an API key. Connect asks you first, then sends one short test message."
      >
        <div className={styles.buttons}>
          <TextField
            className={styles.address}
            aria-label="Claude API key"
            type="password"
            autoComplete="off"
            value={key}
            onChange={(event) => setKey(event.target.value)}
          />
          <Button
            variant="primary"
            disabled={busy || !key.trim()}
            onClick={() => {
              setError(null);
              setAsking(true);
            }}
          >
            Connect
          </Button>
        </div>
      </FormRow>
      <FormRow label="Web tools" note="Only a plugin's own buttons use them, never chat. Claude picks the searches and pages.">
        <span className={styles.plainValue}>Search the web and read pages, at Anthropic</span>
      </FormRow>
      {spendRow(true)}
      {asking && (
        <ConfirmDialog
          title="Connect Claude?"
          tone="primary"
          busy={busy}
          confirmDisabled={!key.trim()}
          confirmLabel={error ? "Try again" : "Connect Claude"}
          cancelLabel="Not now"
          onConfirm={connect}
          onCancel={() => {
            setAsking(false);
            setError(null);
          }}
        >
          <p>
            What you ask, and anything a button adds, leaves this computer and goes to Anthropic. Claude's web search and page
            reading run there too, and Claude picks the searches and pages.
          </p>
          <FormRow
            label="API key"
            note="From your Claude console. A Claude subscription is not an API key. Kept in your system keychain, and never shown again."
          >
            <TextField
              className={styles.address}
              aria-label="API key"
              type="password"
              autoComplete="off"
              value={key}
              onChange={(event) => setKey(event.target.value)}
            />
            <ErrorLine text={error} />
          </FormRow>
          <Inset className={own.note}>
            <p>Connecting sends one short test message, nothing you asked.</p>
            <p>Using Claude costs money on your Claude account. Your local models stay as they are.</p>
          </Inset>
        </ConfirmDialog>
      )}
    </GroupBox>
  );
}
