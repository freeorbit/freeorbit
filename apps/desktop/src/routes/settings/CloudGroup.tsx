import { useCallback, useEffect, useState } from "react";

import { commands, errorText, unwrap, useAction, type CloudService } from "@freeorbit/plugin-client";
import { Button, FormRow, GroupBox, Pill, ErrorLine, Status, TextField } from "@freeorbit/ui-kit";

import styles from "./Settings.module.css";

// app-settings-ai-cloud-setup, app-settings-ai-cloud, and
// app-settings-ai-cloud-default. APP-14: a cloud service sits beside the local
// models and changes none of them. The key goes to the keychain and never comes
// back. `onChange` tells the Assistant group to read its model list again.
export function CloudGroup({ isDefault, onChange }: { isDefault: boolean; onChange: () => void }) {
  const [service, setService] = useState<CloudService | null>(null);
  const [address, setAddress] = useState("");
  const [model, setModel] = useState("");
  const [key, setKey] = useState("");
  const { busy, error, setError, run } = useAction();

  const show = useCallback((next: CloudService) => {
    setService(next);
    setAddress(next.address ?? "");
    setModel(next.model ?? "");
    setKey("");
  }, []);

  useEffect(() => {
    unwrap(commands.cloudService()).then(show, (err: unknown) => setError(errorText(err)));
  }, [setError, show]);

  const act = (action: () => Promise<CloudService>) =>
    void run(async () => {
      show(await action());
      onChange();
    });

  const tag = <Pill>Advanced</Pill>;
  if (!service) {
    return (
      <GroupBox title="Cloud service" icon="provider" tag={tag}>
        <FormRow label="Service address" note={error ? undefined : "Checking the cloud service…"}>
          <ErrorLine text={error} />
        </FormRow>
      </GroupBox>
    );
  }

  if (service.connected) {
    return (
      <GroupBox title="Cloud service" icon="provider" tag={tag}>
        <FormRow
          label="Service address"
          note={
            isDefault
              ? "The service answered. It is your default model now."
              : "The service answered. Nothing you ask goes there until you pick its model."
          }
        >
          <div className={styles.buttons}>
            <span className={styles.plainValue}>{service.address}</span>
            <Button size="small" disabled={busy} onClick={() => act(() => unwrap(commands.checkCloud()))}>
              Check again
            </Button>
          </div>
        </FormRow>
        <FormRow label="Model" note="It is in the Model list above and in each plugin's assistant panel.">
          <span className={styles.plainValue}>{service.model}</span>
        </FormRow>
        <FormRow label="API key" note="Removing the key takes this model off the lists. Plugins using it go back to the default.">
          <div className={styles.buttons}>
            <Status state="done">Saved in your keychain</Status>
            <Button size="small" disabled={busy} onClick={() => act(() => unwrap(commands.removeCloudKey()))}>
              Remove
            </Button>
          </div>
        </FormRow>
        <ErrorLine text={error} />
      </GroupBox>
    );
  }

  return (
    <GroupBox title="Cloud service" icon="provider" tag={tag}>
      <FormRow label="Service address" note="An https address for a service with an OpenAI-compatible API. A ChatGPT or Claude subscription is not an API key.">
        <TextField
          className={styles.address}
          aria-label="Service address"
          placeholder="https://api.example.com"
          spellCheck={false}
          value={address}
          onChange={(event) => setAddress(event.target.value)}
        />
      </FormRow>
      <FormRow label="Model" note="The model name your service gives you.">
        <TextField
          className={styles.address}
          aria-label="Cloud model"
          spellCheck={false}
          value={model}
          onChange={(event) => setModel(event.target.value)}
        />
      </FormRow>
      <FormRow
        label="API key"
        note="Kept in your system keychain, and never shown again. Connecting sends one short test message, nothing you asked, and your local models stay as they are."
      >
        <div className={styles.buttons}>
          <TextField
            className={styles.address}
            aria-label="API key"
            type="password"
            autoComplete="off"
            value={key}
            onChange={(event) => setKey(event.target.value)}
          />
          <Button size="small"
            variant="primary"
            disabled={busy || !address.trim() || !model.trim() || !key.trim()}
            onClick={() => act(() => unwrap(commands.connectCloud(address, model, key)))}
          >
            Connect
          </Button>
        </div>
      </FormRow>
      <ErrorLine text={error} />
    </GroupBox>
  );
}
