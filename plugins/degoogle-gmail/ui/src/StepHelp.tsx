import { useEffect, useState } from "react";

import { commands, unwrap } from "@dealphabet/plugin-client";
import { HelpStrip } from "@dealphabet/ui-kit";

import { PLUGIN } from "./constants.ts";

/** The app remembers Hide per step. The plugin supplies the sentence. */
export function StepHelp({ stepId, title, children }: { stepId: string; title?: string; children: string }) {
  const [hidden, setHidden] = useState<boolean | null>(null);

  useEffect(() => {
    let gone = false;
    unwrap(commands.hiddenHelpSteps(PLUGIN))
      .then((steps) => {
        if (!gone) setHidden(steps.includes(stepId));
      })
      .catch(() => {
        if (!gone) setHidden(false);
      });
    return () => {
      gone = true;
    };
  }, [stepId]);

  if (hidden === null) return null;

  async function set(next: boolean) {
    setHidden(next);
    try {
      const steps = await unwrap(commands.setHelpHidden(PLUGIN, stepId, next));
      setHidden(steps.includes(stepId));
    } catch {
      setHidden(!next);
    }
  }

  return (
    <HelpStrip title={title} hidden={hidden} onHide={() => void set(true)} onShow={() => void set(false)}>
      {children}
    </HelpStrip>
  );
}
