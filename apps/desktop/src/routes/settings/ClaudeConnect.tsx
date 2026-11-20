import { useState } from "react";

import { commands, unwrap, type ClaudeState, type MonthSpend, type useAction } from "@freeorbit/plugin-client";
import { Button, ConfirmDialog, ErrorLine, FormRow, GroupBox, Inset, Pill, TextField } from "@freeorbit/ui-kit";

import { SpendRow } from "./ClaudeSpend.tsx";
import styles from "./Settings.module.css";
import own from "./ClaudeGroup.module.css";

/** The hidden field a Claude API key is typed into, on the row and in the dialog. */
function KeyField({ label, value, onChange }: { label: string; value: string; onChange: (value: string) => void }) {
  return (
    <TextField
      className={styles.address}
      aria-label={label}
      type="password"
      autoComplete="off"
      value={value}
      onChange={(event) => onChange(event.target.value)}
    />
  );
}

type Props = {
  shown: MonthSpend[];
  action: ReturnType<typeof useAction>;
  onState: (state: ClaudeState) => void;
};

/** Claude's group with no key yet: the key row, the web tools, any kept spend, and the Connect dialog. */
export function ClaudeConnect({ shown, action, onState }: Props) {
  const [key, setKey] = useState("");
  const [asking, setAsking] = useState(false);
  const { busy, error, setError, run } = action;

  const connect = () =>
    void run(async () => {
      onState(await unwrap(commands.connectClaude(key)));
      setKey("");
      setAsking(false);
    });

  return (
    <GroupBox title="Claude (Anthropic)" icon="assistant" tag={<Pill>Advanced</Pill>}>
      <FormRow
        label="API key"
        note="From your Claude console. A Claude subscription is not an API key. Connect asks you first, then sends one short test message."
      >
        <div className={styles.buttons}>
          <KeyField label="Claude API key" value={key} onChange={setKey} />
          <Button size="small"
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
      <SpendRow shown={shown} removed />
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
            <KeyField label="API key" value={key} onChange={setKey} />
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
