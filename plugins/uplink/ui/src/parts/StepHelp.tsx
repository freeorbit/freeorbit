import { useHiddenHelp } from "@freeorbit/plugin-client";
import { HelpStrip } from "@freeorbit/ui-kit";

import { PLUGIN } from "../plugin.ts";

/** One step's help strip. The app remembers Hide per step. The plugin supplies the sentence. */
export function StepHelp({ stepId, title, children }: { stepId: string; title?: string; children: string }) {
  const { hidden, set } = useHiddenHelp(PLUGIN, stepId);
  if (hidden === null) return null;
  return (
    <HelpStrip title={title} hidden={hidden} onHide={() => void set(true)} onShow={() => void set(false)}>
      {children}
    </HelpStrip>
  );
}
