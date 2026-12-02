import { useEffect, useState } from "react";

import { commands, unwrap, useAction, type AppMenu } from "@freeorbit/plugin-client";
import { Button, ErrorLine, FormRow, Status } from "@freeorbit/ui-kit";

import styles from "./Settings.module.css";

// The App menu row on app-settings-app-menu, -added, and -moved (APP-48,
// D-APP-155): shown only from an AppImage on Linux, and nothing is written
// until Add.
export function AppMenuRow() {
  const [menu, setMenu] = useState<AppMenu | null>(null);
  const { busy, error, run } = useAction();

  useEffect(() => {
    // A row that cannot be read stays hidden, as on a build with no app menu.
    unwrap(commands.appMenu()).then(setMenu, () => setMenu(null));
  }, []);

  if (!menu || menu.state === "unavailable") return null;

  const add = () => void run(async () => setMenu(await unwrap(commands.addAppMenu())));
  const remove = () => void run(async () => setMenu(await unwrap(commands.removeAppMenu())));

  return (
    <FormRow label="App menu" note={note(menu)}>
      {menu.state === "absent" ? (
        <Button size="small" busy={busy} onClick={add}>
          Add to the app menu
        </Button>
      ) : (
        <div className={styles.buttons}>
          {menu.state === "added" ? (
            <Status state="done">In the app menu</Status>
          ) : (
            <Status state="waiting">Points at an old place</Status>
          )}
          {menu.state === "moved" && (
            <Button size="small" busy={busy} onClick={add}>
              Update
            </Button>
          )}
          <Button size="small" busy={busy} onClick={remove}>
            Remove
          </Button>
        </div>
      )}
      <ErrorLine text={error} />
    </FormRow>
  );
}

function note(menu: AppMenu): string {
  switch (menu.state) {
    case "added":
      return `Starts ${menu.starts}. Remove it before you delete the AppImage.`;
    case "moved":
      return `The entry starts ${menu.starts}, which is not there now. Update points it at this AppImage.`;
    default:
      return "Adds a menu entry and icon in your home folder, for this AppImage. Nothing is written until you add it.";
  }
}
