import { useEffect, useState } from "react";

import { commands } from "./bindings";

/**
 * Whether one step's help is hidden (APP-23), and a way to change it. The app
 * remembers Hide per plugin and step. Null while it is being read.
 */
export function useHiddenHelp(pluginId: string, stepId: string) {
  const [hidden, setHidden] = useState<boolean | null>(null);

  useEffect(() => {
    let gone = false;
    commands
      .hiddenHelpSteps(pluginId)
      .then((result) => {
        if (!gone) setHidden(result.status === "ok" ? result.data.includes(stepId) : false);
      })
      .catch(() => {
        if (!gone) setHidden(false);
      });
    return () => {
      gone = true;
    };
  }, [pluginId, stepId]);

  async function set(next: boolean) {
    setHidden(next);
    try {
      const result = await commands.setHelpHidden(pluginId, stepId, next);
      setHidden(result.status === "ok" ? result.data.includes(stepId) : !next);
    } catch {
      setHidden(!next);
    }
  }

  return { hidden, set };
}
