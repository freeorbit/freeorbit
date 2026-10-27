import { degoogleGmail } from "@dealphabet/degoogle-gmail-ui";
import type { PluginUi } from "@dealphabet/plugin-client";

// The only place, with src-tauri/src/lib.rs, that names plugins.
export const plugins: PluginUi[] = [degoogleGmail];

export function findPlugin(id: string): PluginUi | undefined {
  return plugins.find((plugin) => plugin.id === id);
}
