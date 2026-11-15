import { useNavigate } from "@tanstack/react-router";
import { useCallback, useEffect, useState } from "react";

import {
  commands,
  errorText,
  longDate,
  pickFolder,
  unwrap,
  useAction,
  type Accent,
  type MoveTarget,
  type AppState,
  type Appearance,
  type DataFolder,
  type Look,
} from "@freeorbit/plugin-client";
import { Button, ErrorLine, FormRow, GroupBox, Icon, PageHeader, Segmented as SharedSegmented } from "@freeorbit/ui-kit";

import { useAppState } from "../../app/appState.tsx";
import { ToolServerRows } from "./ToolServerRows.tsx";
import { AssistantGroup } from "./AssistantGroup.tsx";
import { BackupDialog, MoveFolderDialog, RestoreDialog } from "../../parts/DataDialogs.tsx";
import styles from "./Settings.module.css";
import { UpdatesGroup } from "./UpdatesGroup.tsx";

const ACCENTS: { id: Accent; label: string }[] = [
  { id: "blue", label: "Blue" },
  { id: "sage", label: "Sage" },
  { id: "violet", label: "Violet" },
  { id: "amber", label: "Amber" },
];

/** The APP-26 rows: each choice, its label, and its options in order. */
const LOOK_ROWS: {
  key: keyof Look;
  label: string;
  note?: string;
  options: { id: string; label: string }[];
}[] = [
  {
    key: "scheme",
    label: "Scheme",
    note: "The greys behind everything. Sage tints them green.",
    options: [
      { id: "breeze", label: "Breeze" },
      { id: "sage", label: "Sage" },
    ],
  },
  {
    key: "density",
    label: "Density",
    note: "Compact fits more rows on a screen.",
    options: [
      { id: "comfortable", label: "Comfortable" },
      { id: "compact", label: "Compact" },
    ],
  },
  {
    key: "font",
    label: "Font",
    note: "Noto Sans comes with the app. The system font is your desktop's.",
    options: [
      { id: "noto", label: "Noto Sans" },
      { id: "system", label: "System font" },
    ],
  },
  {
    key: "textSize",
    label: "Text size",
    options: [
      { id: "small", label: "Small" },
      { id: "normal", label: "Normal" },
      { id: "large", label: "Large" },
    ],
  },
  {
    key: "corners",
    label: "Corners",
    options: [
      { id: "square", label: "Square" },
      { id: "breeze", label: "Breeze" },
      { id: "round", label: "Round" },
    ],
  },
];

// app-settings and app-settings-custom. APP-18 shows and moves the folder, and
// APP-21 is backup and restore. APP-19 is the Advanced section, which holds the
// tool server (APP-32) while the assistant is on.
// APP-22 is Light or Dark and one accent, and APP-26 the rest of the look, each
// applied at once. Read again reopens APP-01. APP-20 is UpdatesGroup, and APP-12 and APP-17 are AssistantGroup.
export function Settings() {
  const { state, setState } = useAppState();
  const navigate = useNavigate();
  const [folder, setFolder] = useState<DataFolder | null>(null);
  const { busy, error, setError, run } = useAction();
  const [dialog, setDialog] = useState<"backup" | "restore" | null>(null);
  const [moveTo, setMoveTo] = useState<{ path: string; target: MoveTarget } | null>(null);
  const [folderError, setFolderError] = useState<string | null>(null);

  const loadFolder = useCallback(() => {
    unwrap(commands.dataFolder())
      .then(setFolder)
      .catch((err: unknown) => setError(errorText(err)));
  }, [setError]);

  useEffect(loadFolder, [loadFolder]);

  async function chooseFolder() {
    const picked = await pickFolder({ title: "Choose a new data folder" });
    if (!picked) return;
    setFolderError(null);
    // APP-18.7: checked before anything is copied.
    unwrap(commands.checkMoveTarget(picked))
      .then((target) => setMoveTo({ path: picked, target }))
      .catch((err: unknown) => setFolderError(errorText(err)));
  }

  // One change at a time. The new state applies to the whole app at once.
  const save = (action: () => Promise<AppState>) => run(async () => setState(await action()));

  const choose = (appearance: Appearance, accent: Accent) =>
    void save(() => unwrap(commands.setAppearance(appearance, accent)));
  const setLook = (key: keyof Look, value: string) =>
    void save(() => unwrap(commands.setLook({ ...state.look, [key]: value } as Look)));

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
          <FormRow label="Privacy promise" note="What Freeorbit does with your data.">
            <Button onClick={() => void navigate({ to: "/first-run" })}>Read again</Button>
          </FormRow>
        </GroupBox>

        <GroupBox title="Storage and backup" icon="storage">
          <FormRow label="Data folder" note={folder ? `${folder.usedLabel} used.` : undefined}>
            <div className={styles.buttons}>
              <span className={styles.path}>
                <Icon name="folder" />
                {folder ? folder.path : "Reading the folder…"}
              </span>
              <Button disabled={!folder} onClick={() => void chooseFolder()}>
                <Icon name="folder" />
                Change
              </Button>
            </div>
            <ErrorLine text={folderError} />
          </FormRow>
          <FormRow
            label="Backup"
            note={`${
              folder?.lastBackup ? `Last backed up ${longDate(folder.lastBackup)}.` : "Not backed up yet."
            } Saves what your plugins stored, to a file you pick.`}
          >
            <div className={styles.buttons}>
              <Button onClick={() => setDialog("backup")}>
                <Icon name="archive" />
                Back up now
              </Button>
              <Button onClick={() => setDialog("restore")}>Restore</Button>
            </div>
          </FormRow>
        </GroupBox>

        <UpdatesGroup />

        <GroupBox title="Appearance" icon="palette">
          <FormRow label="Theme" note="The app and every plugin use it.">
            <Segmented
              label="Theme"
              options={[
                { id: "light", label: "Light" },
                { id: "dark", label: "Dark" },
              ]}
              value={state.appearance}
              busy={busy}
              onChoose={(id) => choose(id as Appearance, state.accent)}
            />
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
                  onClick={() => choose(state.appearance, item.id)}
                >
                  <span className={styles.dot} data-swatch={item.id} />
                </button>
              ))}
              <span className={styles.accentName}>{accentName}</span>
            </div>
          </FormRow>
          {LOOK_ROWS.map((row) => (
            <FormRow key={row.key} label={row.label} note={row.note}>
              <Segmented
                label={row.label}
                options={row.options}
                value={state.look[row.key]}
                busy={busy}
                onChoose={(id) => setLook(row.key, id)}
              />
            </FormRow>
          ))}
          <FormRow label="" note="Puts every appearance choice back, theme and accent too.">
            <Button disabled={busy} onClick={() => void save(() => unwrap(commands.resetAppearance()))}>
              Reset to defaults
            </Button>
          </FormRow>
        </GroupBox>

        <AssistantGroup />

        <GroupBox title="Advanced" icon="tools">
          {state.assistantOn ? (
            <ToolServerRows />
          ) : (
            <p className={styles.empty}>
              No advanced settings yet. The app's own technical settings will go here. A plugin shows its advanced
              options where they belong, marked Advanced.
            </p>
          )}
        </GroupBox>
      </div>
      <ErrorLine text={error} />
      {dialog === "backup" && (
        <BackupDialog
          onDone={() => {
            setDialog(null);
            loadFolder();
          }}
          onCancel={() => setDialog(null)}
        />
      )}
      {dialog === "restore" && <RestoreDialog onCancel={() => setDialog(null)} />}
      {folder && moveTo && (
        <MoveFolderDialog
          from={folder.path}
          to={moveTo.path}
          freeorbit={moveTo.target === "freeorbit"}
          usedLabel={folder.usedLabel}
          onCancel={() => setMoveTo(null)}
        />
      )}
    </div>
  );
}

/** A row of buttons for one choice, as a Breeze segmented button. The words say which is chosen. */
function Segmented({
  label,
  options,
  value,
  busy,
  onChoose,
}: {
  label: string;
  options: { id: string; label: string }[];
  value: string;
  busy: boolean;
  onChoose: (id: string) => void;
}) {
  return (
    <SharedSegmented
      label={label}
      options={options.map((option) => ({ value: option.id, label: option.label }))}
      value={value}
      disabled={busy}
      onChange={onChoose}
    />
  );
}
