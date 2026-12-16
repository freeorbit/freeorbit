import { crosslink } from "@freeorbit/crosslink-ui";
import { downlink } from "@freeorbit/downlink-ui";
import { uplink } from "@freeorbit/uplink-ui";
import type { PluginUi } from "@freeorbit/plugin-client";

// The only place, with crates/builtin-plugins, that names plugins.
export const plugins: PluginUi[] = [uplink, downlink, crosslink];

export function findPlugin(id: string): PluginUi | undefined {
  return plugins.find((plugin) => plugin.id === id);
}
