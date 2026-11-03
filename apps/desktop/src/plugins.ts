import { degoogleGmail } from "@freeorbit/degoogle-gmail-ui";
import type { PluginUi } from "@freeorbit/plugin-client";

// The only place, with src-tauri/src/lib.rs, that names plugins.
export const plugins: PluginUi[] = [degoogleGmail];

export function findPlugin(id: string): PluginUi | undefined {
  return plugins.find((plugin) => plugin.id === id);
}
