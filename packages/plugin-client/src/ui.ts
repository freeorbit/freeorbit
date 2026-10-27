import type { ComponentType } from "react";

/** One part of a plugin, opened as a full page under the plugin overview. */
export interface PluginPart {
  id: string;
  label: string;
  page: ComponentType;
}

/**
 * What a plugin's UI package exports. The shell lists these in
 * apps/desktop/src/plugins.ts. `id` matches the plugin's manifest.toml.
 */
export interface PluginUi {
  id: string;
  name: string;
  overview: ComponentType;
  parts: PluginPart[];
}
