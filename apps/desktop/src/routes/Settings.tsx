import { useNavigate } from "@tanstack/react-router";
import { useEffect, useState } from "react";

import { commands, errorText, unwrap, type Accent, type Appearance, type DataFolder } from "@dealphabet/plugin-client";
import { Button, FormRow, GroupBox, Icon, PageHeader, Switch } from "@dealphabet/ui-kit";

import { useAppState } from "../appState.tsx";
import styles from "./Settings.module.css";

const ACCENTS: { id: Accent; label: string; swatch: string }[] = [
  { id: "blue", label: "Blue", swatch: "#6cb4e8" },
  { id: "sage", label: "Sage", swatch: "#8fbfb2" },
  { id: "violet", label: "Violet", swatch: "#b2a2d6" },
  { id: "amber", label: "Amber", swatch: "#d6b27e" },
];

// app-settings, for this chunk. APP-18 shows the folder and does not move it.
// APP-19 is the advanced toggle. APP-22 is Light or Dark and one accent.
// Read again reopens APP-01. Backup, update, and the assistant are later chunks.
export function Settings() {
  const { state, setState } = useAppState();
  const navigate = useNavigate();
  const [folder, setFolder] = useState<DataFolder | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    let gone = false;
    void unwrap(commands.dataFolder())
      .then((next) => {
        if (!gone) setFolder(next);
      })
      .catch((err: unknown) => {
        if (!gone) setError(errorText(err));
      });
    return () => {
      gone = true;
    };
  }, []);

  async function setAdvanced(on: boolean) {
    setBusy(true);
    setError(null);
    try {
      setState(await unwrap(commands.setAdvancedMode(on)));
    } catch (err) {
      setError(errorText(err));
    } finally {
      setBusy(false);
    }
  }

  async function choose(appearance: Appearance, accent: Accent) {
    setBusy(true);
    setError(null);
    try {
      setState(await unwrap(commands.setAppearance(appearance, accent)));
    } catch (err) {
      setError(errorText(err));
    } finally {
      setBusy(false);
    }
  }

  const accentName = ACCENTS.find((item) => item.id === state.accent)?.label ?? "Blue";

  return (
    <div>
      <PageHeader
        path={[{ label: "Settings" }]}
        title="Settings"
        lead="Change any of this at any time. Your moves are not reset."
      />
      <div className={styles.form}>
        <GroupBox title="Privacy" icon="privacy">
          <FormRow label="Privacy promise" note="What Dealphabet does with your data.">
            <Button onClick={() => void navigate({ to: "/first-run" })}>Read again</Button>
          </FormRow>
        </GroupBox>

        <GroupBox title="Storage and backup" icon="storage">
          <FormRow label="Data folder" note={folder ? `${folder.usedLabel} used.` : undefined}>
            <span className={styles.path}>
              <Icon name="folder" />
              {folder ? folder.path : "Reading the folder…"}
            </span>
          </FormRow>
        </GroupBox>

        <GroupBox title="Appearance" icon="palette">
          <FormRow label="Theme" note="The app and every plugin use it.">
            <div className={styles.segment} role="radiogroup" aria-label="Theme">
              <button
                type="button"
                role="radio"
                aria-checked={state.appearance === "light"}
                disabled={busy}
                onClick={() => void choose("light", state.accent)}
              >
                Light
              </button>
              <button
                type="button"
                role="radio"
                aria-checked={state.appearance === "dark"}
                disabled={busy}
                onClick={() => void choose("dark", state.accent)}
              >
                Dark
              </button>
            </div>
          </FormRow>
          <FormRow label="Accent" note="The main button and the selected item.">
            <div className={styles.swatches} role="radiogroup" aria-label="Accent">
              {ACCENTS.map((item) => (
                <button
                  key={item.id}
                  type="button"
                  role="radio"
                  aria-checked={state.accent === item.id}
                  aria-label={item.label}
                  className={styles.swatch}
                  disabled={busy}
                  onClick={() => void choose(state.appearance, item.id)}
                >
                  <span className={styles.dot} style={{ background: item.swatch }} />
                </button>
              ))}
              <span className={styles.accentName}>{accentName}</span>
            </div>
          </FormRow>
        </GroupBox>

        <GroupBox title="Advanced" icon="tools">
          <FormRow
            label="Advanced mode"
            note="Shows the technical options each plugin defines. What those are depends on the plugin."
          >
            <Switch
              checked={state.advancedMode}
              label="Advanced mode"
              disabled={busy}
              onChange={(on) => void setAdvanced(on)}
            />
            <span className={styles.switchState}>{state.advancedMode ? "On" : "Off"}</span>
          </FormRow>
        </GroupBox>
      </div>
      {error && (
        <p role="alert" className={styles.error}>
          {error}
        </p>
      )}
    </div>
  );
}
