import { longDate, type DataFolder } from "@freeorbit/plugin-client";
import { Button, ErrorLine, FormRow, GroupBox, Icon } from "@freeorbit/ui-kit";

import styles from "./Settings.module.css";

type Props = {
  folder: DataFolder | null;
  folderError: string | null;
  onChange: () => void;
  onBackup: () => void;
  onRestore: () => void;
};

// The Storage and backup group on app-settings. APP-18 shows the folder and
// starts a move, and APP-21 opens backup and restore.
export function StorageGroup({ folder, folderError, onChange, onBackup, onRestore }: Props) {
  return (
    <GroupBox title="Storage and backup" icon="storage">
      <FormRow label="Data folder" note={folder ? `${folder.usedLabel} used.` : undefined}>
        <div className={styles.buttons}>
          <span className={styles.path}>
            <Icon name="folder" />
            {folder ? folder.path : "Reading the folder…"}
          </span>
          <Button size="small" disabled={!folder} onClick={onChange}>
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
          <Button size="small" onClick={onBackup}>
            <Icon name="archive" />
            Back up now
          </Button>
          <Button size="small" onClick={onRestore}>Restore</Button>
        </div>
      </FormRow>
    </GroupBox>
  );
}
