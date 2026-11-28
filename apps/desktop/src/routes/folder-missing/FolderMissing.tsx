import { useEffect, useState, type ReactNode } from "react";

import { commands, errorText, pickFolder, unwrap } from "@freeorbit/plugin-client";
import { Button, ErrorLine, Icon, PageHeader } from "@freeorbit/ui-kit";

import { AppLogo } from "../../shell/AppLogo.tsx";
import styles from "./FolderMissing.module.css";

/** Shows the app, or the missing-folder screen when launch could not find the data. */
export function DataFolderGate({ children }: { children: ReactNode }) {
  const [missing, setMissing] = useState<string | null | undefined>(undefined);

  useEffect(() => {
    void commands.missingDataFolder().then(setMissing);
  }, []);

  if (missing === undefined) return null;
  return missing === null ? children : <FolderMissing path={missing} />;
}

// app-folder-missing. APP-18: an unplugged disk must not look like lost data,
// so nothing is created here. The saved look is in the folder, so this uses the default.
function FolderMissing({ path }: { path: string }) {
  const [error, setError] = useState<string | null>(null);

  async function useAnother() {
    setError(null);
    const picked = await pickFolder({ title: "Find your data folder" });
    if (!picked) return;
    try {
      await unwrap(commands.chooseDataFolder(picked));
    } catch (err) {
      setError(errorText(err));
    }
  }

  return (
    <div className={styles.page}>
      <div className={styles.brand} data-tauri-drag-region="deep">
        <AppLogo size={24} />
        Freeorbit
      </div>
      <div className={styles.body}>
        <PageHeader
          title="Your data folder is not there"
          lead="Freeorbit keeps your data in this folder, and it cannot find it. If it is on a disk that is not plugged in, connect the disk and try again."
        />
        <div className={styles.path}>{path}</div>
        <div className={styles.actions}>
          <Button variant="primary" onClick={() => void commands.retryDataFolder()}>
            Try again
          </Button>
          <Button onClick={() => void useAnother()}>
            <Icon name="folder" />
            Use another folder
          </Button>
        </div>
        <p className={styles.note}>Your data has not been changed. Use another folder if you moved it yourself.</p>
        <ErrorLine text={error} />
      </div>
    </div>
  );
}
