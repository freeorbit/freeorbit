import { pickFolder } from "@freeorbit/plugin-client";
import { Button } from "@freeorbit/ui-kit";

import styles from "./Ship.module.css";

/** Ask for the repository copy's folder; `onPath` takes the one picked (MOD-276). */
export async function chooseRepo(onPath: (path: string) => Promise<void>): Promise<void> {
  const path = await pickFolder({ title: "Your copy of the Freeorbit repository" });
  if (path) await onPath(path);
}

/** What shows before a repository copy is picked (GM-41, D-GM-135). */
export function ChooseRepoPrompt({ why, busy, onChoose }: { why: string; busy: boolean; onChoose: () => void }) {
  return (
    <>
      <p className={styles.secondary}>Choose your copy of the Freeorbit repository. {why}</p>
      <Button onClick={onChoose} disabled={busy}>
        Choose the repository folder
      </Button>
    </>
  );
}
