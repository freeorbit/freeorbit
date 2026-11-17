import { useCallback, useEffect, useState } from "react";

import {
  commands,
  errorText,
  unwrap,
  useAction,
  useLive,
  SETTINGS,
  JOBS,
  type AppState,
  type AssistantSettings,
  type FoundModels,
  type ModelStatus,
} from "@freeorbit/plugin-client";

import { useAppState } from "../../app/appState.tsx";
import { useCloudConfirm } from "../../shell/assistant/CloudConfirm.tsx";

const NOTHING_FOUND: FoundModels = { ollamaAnswering: false, choices: [] };

/** The assistant settings, the models found, and a running download, with what changes them. */
export function useAssistantModels() {
  const { setState } = useAppState();
  const [settings, setSettings] = useState<AssistantSettings | null>(null);
  const [found, setFound] = useState<FoundModels>(NOTHING_FOUND);
  const [status, setStatus] = useState<ModelStatus | null>(null);
  const [picked, setPicked] = useState<string | null>(null);
  const [address, setAddress] = useState("");
  const [looking, setLooking] = useState(false);
  const { error, setError, run } = useAction();
  const { choose, dialog } = useCloudConfirm(setError);

  const look = useCallback(async () => {
    setLooking(true);
    try {
      setFound(await unwrap(commands.findModels()));
    } catch (err) {
      setError(errorText(err));
    } finally {
      setLooking(false);
    }
  }, [setError]);

  const load = useCallback(async () => {
    const [next, models] = await Promise.all([unwrap(commands.assistantSettings()), unwrap(commands.modelStatus())]);
    setSettings(next);
    setStatus(models);
    setAddress(next.address);
    if (next.on) await look();
  }, [look]);

  useEffect(() => {
    load().catch((err: unknown) => setError(errorText(err)));
  }, [load, setError]);

  // While a download runs, show its progress. When it ends, read everything again.
  const running = status?.download != null && !status.download.failed;
  useLive(
    () => unwrap(commands.modelStatus()),
    [SETTINGS, JOBS],
    {
      onData: (next) => {
        setStatus(next);
        if (next.download === null || next.download.failed) {
          void run(async () => {
            setState(await unwrap(commands.appState()));
            await load();
          });
        }
      },
      onError: (err) => setError(errorText(err)),
    },
    running,
  );

  const act = (action: () => Promise<unknown>) =>
    run(async () => {
      await action();
      await load();
    });

  const change = (action: () => Promise<AppState>) => act(async () => setState(await action()));

  function saveAddress() {
    if (settings && address.trim() !== settings.address) {
      void change(() => unwrap(commands.setOllamaAddress(address)));
    }
  }

  // Check again uses the address as typed, even before the field is left (E2E-044).
  function lookAgain() {
    if (settings && address.trim() !== settings.address) saveAddress();
    else void look();
  }

  return {
    settings,
    found,
    status,
    picked,
    setPicked,
    address,
    setAddress,
    looking,
    error,
    running,
    look,
    load,
    act,
    change,
    saveAddress,
    lookAgain,
    choose,
    dialog,
  };
}
