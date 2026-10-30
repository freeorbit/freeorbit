import { useCallback, useEffect, useState } from "react";

import {
  commands,
  errorText,
  unwrap,
  type AppState,
  type AssistantSettings,
} from "@dealphabet/plugin-client";
import { Button, FormRow, GroupBox, Pill, Switch } from "@dealphabet/ui-kit";

import { useAppState } from "../appState.tsx";
import styles from "./Settings.module.css";

/** What the Model row says under the list. */
function modelNote(models: string[] | null, here: boolean, looking: boolean): string {
  if (looking) return "Looking for models…";
  if (models === null) return "Ollama is not answering at the address below. Start it, then check again.";
  if (models.length === 0) return "Ollama is answering, and has no models yet. Pull one, then check again.";
  const found = models.length === 1 ? "1 model" : `${models.length} models`;
  const where = here ? "on this computer" : "at that address";
  return `${found} found in Ollama ${where}. Every plugin uses this one unless you pick another.`;
}

// The Assistant group on app-settings, app-settings-ai-ollama, -remote, and
// -none. APP-12: off on a fresh install, and nothing is looked for while off.
// APP-17: the default model and, marked Advanced, where Ollama is. The screen
// says so when what the user asks goes to another computer.
export function AssistantGroup() {
  const { setState } = useAppState();
  const [settings, setSettings] = useState<AssistantSettings | null>(null);
  const [models, setModels] = useState<string[] | null>(null);
  const [address, setAddress] = useState("");
  const [looking, setLooking] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const look = useCallback(async () => {
    setLooking(true);
    try {
      setModels((await unwrap(commands.findModels())) ?? null);
    } catch (err) {
      setError(errorText(err));
    } finally {
      setLooking(false);
    }
  }, []);

  const load = useCallback(async () => {
    const next = await unwrap(commands.assistantSettings());
    setSettings(next);
    setAddress(next.address);
    if (next.on) await look();
  }, [look]);

  useEffect(() => {
    load().catch((err: unknown) => setError(errorText(err)));
  }, [load]);

  async function change(action: () => Promise<AppState>) {
    setError(null);
    try {
      setState(await action());
      await load();
    } catch (err) {
      setError(errorText(err));
    }
  }

  function saveAddress() {
    if (settings && address.trim() !== settings.address) {
      void change(() => unwrap(commands.setOllamaAddress(address)));
    }
  }

  if (!settings) {
    return error ? (
      <GroupBox title="Assistant" icon="assistant">
        <p role="alert" className={styles.error}>
          {error}
        </p>
      </GroupBox>
    ) : null;
  }
  const here = settings.onThisComputer;
  const choices = models ?? [];
  const chosen = settings.defaultModel ?? "";

  return (
    <GroupBox title="Assistant" icon="assistant">
      <FormRow
        label="Assistant"
        note={
          settings.on
            ? "Plugins work the same without it. Your progress is not reset."
            : "Plugins work the same without it. When on, Explain and Draft buttons appear next to the things they help with."
        }
      >
        <div className={styles.buttons}>
          <Switch
            label="Assistant"
            checked={settings.on}
            onChange={(on) => void change(() => unwrap(commands.setAssistantOn(on)))}
          />
          <span>{settings.on ? "On" : "Off"}</span>
        </div>
      </FormRow>
      <FormRow
        label="Where it runs"
        off={!settings.on}
        note={
          !settings.on
            ? "A cloud model is a separate choice."
            : here
              ? "Nothing leaves this computer."
              : "What you ask goes to the address below."
        }
      >
        <span className={styles.plainValue}>{here ? "On this computer" : "Another computer"}</span>
      </FormRow>
      <FormRow
        label="Model"
        off={!settings.on}
        note={settings.on ? modelNote(models, here, looking) : "Picked when you turn the assistant on."}
      >
        {settings.on ? (
          <div className={styles.buttons}>
            {choices.length > 0 ? (
              <select
                className={styles.select}
                aria-label="Model"
                value={chosen}
                onChange={(event) => {
                  const model = event.target.value;
                  void change(() => unwrap(commands.setDefaultModel(model)));
                }}
              >
                {!choices.includes(chosen) && <option value={chosen}>{chosen || "Pick a model"}</option>}
                {choices.map((model) => (
                  <option key={model} value={model}>
                    {model}
                  </option>
                ))}
              </select>
            ) : (
              <span>None found</span>
            )}
            <Button disabled={looking} onClick={() => void look()}>
              Check again
            </Button>
          </div>
        ) : (
          <span className={styles.plainValue}>None chosen</span>
        )}
      </FormRow>
      {settings.on && (
        <FormRow
          label="Ollama address"
          note={
            here
              ? "Change this if Ollama runs on another computer."
              : "This is another computer. The app sends it what you ask, only while the assistant is on."
          }
        >
          <div className={styles.buttons}>
            <input
              className={styles.address}
              aria-label="Ollama address"
              spellCheck={false}
              value={address}
              onChange={(event) => setAddress(event.target.value)}
              onBlur={saveAddress}
              onKeyDown={(event) => {
                if (event.key === "Enter") saveAddress();
              }}
            />
            <Pill>Advanced</Pill>
          </div>
        </FormRow>
      )}
      {error && (
        <p role="alert" className={styles.error}>
          {error}
        </p>
      )}
    </GroupBox>
  );
}
