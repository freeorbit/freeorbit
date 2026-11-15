import { commands, type DownlinkTarget, pickedName, pickSaveTarget, unwrap } from "@freeorbit/plugin-client";

import { today } from "../text/today.ts";
import { safeFileName } from "../text/fileName.ts";

/** Ask where to save, then write the requests there as CSV (DR-16). No target is every request. The file's name, or null if the user cancelled. */
export async function exportRequests(target: DownlinkTarget | null, name: string): Promise<string | null> {
  const path = await pickSaveTarget({
    title: "Export your requests",
    defaultPath: `${safeFileName(name)}.csv`,
    filters: [{ name: "CSV", extensions: ["csv"] }],
  });
  if (!path) return null;
  await unwrap(commands.downlinkExport(target, path, today()));
  return pickedName(path);
}
