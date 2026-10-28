import { useNavigate } from "@tanstack/react-router";
import { useEffect, useState } from "react";

import { commands, unwrap, type Accent, type Appearance, type DataFolder } from "@dealphabet/plugin-client";
import { Button, InfoList, InfoRow, PageHeader, SectionLabel, Switch } from "@dealphabet/ui-kit";

import { useAppState } from "../appState.tsx";
import styles from "./Settings.module.css";

const ACCENTS: { id: Accent; label: string; swatch: string }[] = [
  { id: "sage", label: "Sage", swatch: "#8fbfb2" },
  { id: "blue", label: "Blue", swatch: "#8fa9d6" },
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
        if (!gone) setError(err instanceof Error ? err.message : String(err));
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
      setError(err instanceof Error ? err.message : String(err));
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
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  }

  const folderDetail = folder ? `${folder.path}. ${folder.usedLabel} used.` : "Reading the folder…";
  const accentName = ACCENTS.find((item) => item.id === state.accent)?.label ?? "Sage";

  return (
    <div>
      <PageHeader
        title="Settings"
        lead="Change any of this at any time. Your moves are not reset."
      />
      <div className={styles.columns}>
        <div className={styles.column}>
          <section>
            <SectionLabel>Privacy</SectionLabel>
            <InfoList label="Privacy">
              <InfoRow
                title="Privacy promise"
                detail="What Dealphabet does with your data."
                trailing={
                  <Button onClick={() => void navigate({ to: "/first-run" })}>Read again</Button>
                }
              />
            </InfoList>
          </section>
          <section>
            <SectionLabel>Storage and backup</SectionLabel>
            <InfoList label="Storage">
              <InfoRow title="Data folder" detail={folderDetail} />
            </InfoList>
          </section>
        </div>
        <div className={styles.column}>
          <section>
            <SectionLabel>Appearance</SectionLabel>
            <InfoList variant="joined" label="Appearance">
              <InfoRow
                title="Theme"
                detail="The app and every plugin use it."
                trailing={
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
                }
              />
              <InfoRow
                title="Accent"
                detail="The main button and the selected item."
                trailing={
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
                }
              />
            </InfoList>
          </section>
          <section>
            <SectionLabel>Advanced</SectionLabel>
            <InfoList label="Advanced">
              <InfoRow
                title="Advanced mode"
                detail="Shows the technical options each plugin defines. What those are depends on the plugin."
                trailing={
                  <Switch
                    checked={state.advancedMode}
                    label="Advanced mode"
                    disabled={busy}
                    onChange={(on) => void setAdvanced(on)}
                  />
                }
              />
            </InfoList>
          </section>
        </div>
      </div>
      {error && (
        <p role="alert" className={styles.error}>
          {error}
        </p>
      )}
    </div>
  );
}
