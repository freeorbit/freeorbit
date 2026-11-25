import { useNavigate } from "@tanstack/react-router";
import { useCallback, useEffect, useState } from "react";

import {
  commands,
  errorText,
  pickFolder,
  unwrap,
  useAction,
  type MoveTarget,
  type AppState,
  type DataFolder,
} from "@freeorbit/plugin-client";
import { Button, ErrorLine, FormRow, GroupBox, PageHeader } from "@freeorbit/ui-kit";

import { useAppState } from "../../app/appState.tsx";
import { AppearanceGroup } from "./AppearanceGroup.tsx";
import { LaunchGroup } from "./LaunchGroup.tsx";
import { ToolServerRows } from "./ToolServerRows.tsx";
import { AssistantGroup } from "./AssistantGroup.tsx";
import { BackupDialog, MoveFolderDialog, RestoreDialog } from "../../parts/DataDialogs.tsx";
import styles from "./Settings.module.css";
import { StorageGroup } from "./StorageGroup.tsx";
import { UpdatesGroup } from "./UpdatesGroup.tsx";

// app-settings and app-settings-custom. APP-18 moves the folder and APP-21 is
// backup and restore, shown in StorageGroup. APP-19 is the Advanced section,
// which holds the tool server (APP-32) while the assistant is on. Read again
// reopens APP-01. APP-22 and APP-26 are AppearanceGroup, APP-20 is UpdatesGroup,
// and APP-12 and APP-17 are AssistantGroup. APP-11.6 is LaunchGroup.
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
            <Button size="small" onClick={() => void navigate({ to: "/first-run" })}>Read again</Button>
          </FormRow>
        </GroupBox>

        <LaunchGroup busy={busy} save={save} />

        <StorageGroup
          folder={folder}
          folderError={folderError}
          onChange={() => void chooseFolder()}
          onBackup={() => setDialog("backup")}
          onRestore={() => setDialog("restore")}
        />

        <UpdatesGroup />

        <AppearanceGroup busy={busy} save={save} />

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
