import { commands, type DownlinkTarget, pickSaveTarget, unwrap } from "@freeorbit/plugin-client";

import { today } from "../today.ts";

/** Ask where to save, then write the requests there as CSV (DR-16). No target is every request. False if the user cancelled. */
export async function exportRequests(target: DownlinkTarget | null, name: string): Promise<boolean> {
  const path = await pickSaveTarget({
    title: "Export your requests",
    defaultPath: `${name}.csv`,
    filters: [{ name: "CSV", extensions: ["csv"] }],
  });
  if (!path) return false;
  await unwrap(commands.downlinkExport(target, path, today()));
  return true;
}
