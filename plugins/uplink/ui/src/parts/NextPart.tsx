import { openPart } from "@freeorbit/plugin-client";
import { Button, Icon } from "@freeorbit/ui-kit";

import { PLUGIN } from "../plugin.ts";
import { partLabel, type PartId } from "./partList.ts";

/**
 * A finished part's way straight on to the next, in its header, so the user
 * need not go back to the overview (D-GM-143).
 */
export function NextPart({ to }: { to: Exclude<PartId, "prepare"> }) {
  return (
    <Button variant="primary" onClick={() => openPart(PLUGIN, to)}>
      Next: {partLabel(to)}
      <Icon name="next" />
    </Button>
  );
}
