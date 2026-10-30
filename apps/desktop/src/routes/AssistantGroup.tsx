import { useCallback, useEffect, useState } from "react";

import {
  commands,
  errorText,
  unwrap,
  type AppState,
  type AssistantSettings,
  type FoundModels,
  type ModelStatus,
} from "@dealphabet/plugin-client";
import { Button, FormRow, GroupBox, Icon, Pill, Select, Switch } from "@dealphabet/ui-kit";

import { useAppState } from "../appState.tsx";
import styles from "./Settings.module.css";

const NOTHING_FOUND: FoundModels = { ollamaAnswering: false, choices: [] };

/** What the Model row says under the list. */
function modelNote(found: FoundModels, settings: AssistantSettings, freed: string | null, looking: boolean): string {
  if (looking) return "Looking for models…";
  if (freed) {
    return `Downloaded, and answering on this computer. Every plugin uses this one unless you pick another. Remove frees ${freed}.`;
  }
  const served = found.choices.filter((choice) => !choice.downloaded).length;
  if (!found.ollamaAnswering) {
    return found.choices.length > 0
      ? "Ollama is not answering, so only downloaded models are listed."
      : "Ollama is not answering at the address below. Start it, then check again.";
  }
  if (served === 0) return "Ollama is answering, and has no models yet. Pull one, then check again.";
  const count = served === 1 ? "1 model" : `${served} models`;
  const where = settings.onThisComputer ? "on this computer" : "at that address";
  return `${count} found in Ollama ${where}. Every plugin uses this one unless you pick another.`;
}

// The Assistant group on app-settings and the app-settings-ai frames. APP-12:
// off on a fresh install, and nothing is looked for while off. APP-13: a
// download only when the user presses it, with the size, memory, and sources
// first. APP-17: the default model and, marked Advanced, where Ollama is.
export function AssistantGroup() {
  const { setState } = useAppState();
  const [settings, setSettings] = useState<AssistantSettings | null>(null);
  const [found, setFound] = useState<FoundModels>(NOTHING_FOUND);
  const [status, setStatus] = useState<ModelStatus | null>(null);
  const [picked, setPicked] = useState<string | null>(null);
  const [address, setAddress] = useState("");
  const [looking, setLooking] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const look = useCallback(async () => {
    setLooking(true);
    try {
      setFound(await unwrap(commands.findModels()));
    } catch (err) {
      setError(errorText(err));
    } finally {
      setLooking(false);
    }
  }, []);

  const load = useCallback(async () => {
    const [next, models] = await Promise.all([unwrap(commands.assistantSettings()), unwrap(commands.modelStatus())]);
    setSettings(next);
    setStatus(models);
    setAddress(next.address);
    if (next.on) await look();
  }, [look]);

  useEffect(() => {
    load().catch((err: unknown) => setError(errorText(err)));
  }, [load]);

  // While a download runs, show its progress. When it ends, read everything again.
  const running = status?.download != null && !status.download.failed;
  useEffect(() => {
    if (!running) return;
    const timer = setInterval(() => {
      void unwrap(commands.modelStatus()).then((next) => {
        setStatus(next);
        if (next.download === null || next.download.failed) {
          void unwrap(commands.appState()).then(setState);
          void load();
        }
      });
    }, 1000);
    return () => clearInterval(timer);
  }, [running, load, setState]);

  async function change(action: () => Promise<AppState>) {
    setError(null);
    try {
      setState(await action());
      await load();
    } catch (err) {
      setError(errorText(err));
    }
  }

  async function act(action: () => Promise<unknown>) {
    setError(null);
    try {
      await action();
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

  if (!settings || !status) {
    return error ? (
      <GroupBox title="Assistant" icon="assistant">
        <p role="alert" className={styles.error}>
          {error}
        </p>
      </GroupBox>
    ) : null;
  }
  const here = settings.onThisComputer;
  const chosen = settings.defaultModel ?? "";
  const download = status.download;
  const toFetch = status.options.filter((option) => !option.downloaded);
  const option = toFetch.find((item) => item.id === picked) ?? toFetch.find((item) => item.recommended) ?? toFetch[0];
  const downloaded = found.choices.find((choice) => choice.id === chosen && choice.downloaded);
  const freed = downloaded ? (status.options.find((item) => item.id === chosen)?.sizeLabel ?? null) : null;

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
      {settings.on && running && download ? (
        <FormRow
          label="Model"
          note={`${download.message}. You can keep using Dealphabet, or close it and the download carries on next time.`}
        >
          <div className={styles.wide}>
            <div className={styles.buttons}>
              <span>{download.label}</span>
              <Pill>Downloading</Pill>
              <Button onClick={() => void act(() => unwrap(commands.cancelModelDownload()))}>Cancel</Button>
            </div>
            <div className={styles.progress} role="progressbar" aria-valuenow={download.percent}>
              <span style={{ width: `${download.percent}%` }} />
            </div>
          </div>
        </FormRow>
      ) : (
        <FormRow
          label="Model"
          off={!settings.on}
          note={settings.on ? modelNote(found, settings, freed, looking) : "Picked when you turn the assistant on."}
        >
          {settings.on ? (
            <div className={styles.buttons}>
              {found.choices.length > 0 ? (
                <Select
                  label="Model"
                  placeholder="Pick a model"
                  value={chosen}
                  options={found.choices.map((choice) => ({ value: choice.id, label: choice.label }))}
                  onChange={(model) => void change(() => unwrap(commands.setDefaultModel(model)))}
                />
              ) : (
                <span>None found</span>
              )}
              <Button disabled={looking} onClick={() => void look()}>
                Check again
              </Button>
              {downloaded && (
                <Button variant="danger" onClick={() => void change(() => unwrap(commands.removeModel(chosen)))}>
                  Remove
                </Button>
              )}
            </div>
          ) : (
            <span className={styles.plainValue}>None chosen</span>
          )}
        </FormRow>
      )}
      {settings.on && !running && status.canDownload && option && (
        <FormRow
          label="Download"
          note={`Needs ${option.memoryLabel} of memory. Comes from Hugging Face and GitHub, which see your internet address. Saved in your data folder, not in backups.`}
        >
          <div className={styles.buttons}>
            <Select
              label="Model to download"
              value={option.id}
              options={toFetch.map((item) => ({ value: item.id, label: `${item.label}, ${item.sizeLabel}` }))}
              onChange={setPicked}
            />
            {option.recommended && <Pill tone="accent">Recommended</Pill>}
            <Button onClick={() => void act(() => unwrap(commands.startModelDownload(option.id)))}>
              <Icon name="download" />
              Download
            </Button>
          </div>
        </FormRow>
      )}
      {download?.failed && (
        <p role="alert" className={styles.error}>
          {download.message}
        </p>
      )}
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
