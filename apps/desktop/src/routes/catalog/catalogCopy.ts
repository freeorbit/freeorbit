import type { PluginCatalogCopy } from "@freeorbit/plugin-client";

import { findPlugin } from "../../plugins.ts";

/** Used when a plugin does not supply its own catalog sentences. */
const GENERIC: Required<PluginCatalogCopy> = {
  deleted: ["What this plugin saved", "Its progress and choices"],
  kept: ["Anything outside this computer", "Other plugins' data", "Backup files you saved"],
  uninstallLead:
    "This removes the plugin from Freeorbit. It does not change anything outside this computer.",
  keepData: "What this plugin saved stays. Install it again later to carry on.",
  deleteData: "Removes what this plugin saved on this computer. This cannot be undone.",
  turnedOff: "What this plugin saved stays on this computer. Turn it on to carry on where you left off.",
  whileOff: "Does its work",
  deleteHint: "Deleting data does not change anything outside this computer.",
};

/** The plugin's sentences where it supplied them, and the generic line otherwise. */
export function catalogCopy(pluginId: string): Required<PluginCatalogCopy> {
  return { ...GENERIC, ...findPlugin(pluginId)?.catalogCopy };
}
