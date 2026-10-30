import type { ComponentType, ReactNode } from "react";

/** One part of a plugin, opened as a full page under the plugin overview. */
export interface PluginPart {
  id: string;
  label: string;
  page: ComponentType;
}

/**
 * Catalog sentences a plugin can supply. Each one is optional.
 * The shell uses a generic line when the plugin leaves it out.
 */
export interface PluginCatalogCopy {
  /** Lines under "Deleted from this computer". */
  deleted?: string[];
  /** Lines under "Not deleted". */
  kept?: string[];
  /** The sentence under the uninstall title. */
  uninstallLead?: string;
  /** "Keep my data" detail. */
  keepData?: string;
  /** "Delete my data too" detail. */
  deleteData?: string;
  /** The turned-off card. */
  turnedOff?: string;
  /** First row of "While it is off". The shell always shows No. */
  whileOff?: string;
  /** The hint beside Delete data. */
  deleteHint?: string;
}

/**
 * What a plugin's UI package exports. The shell lists these in
 * apps/desktop/src/plugins.ts. `id` matches the plugin's manifest.toml.
 */
export interface PluginUi {
  id: string;
  name: string;
  /** The plugin's icon in the sidebar, drawn with the ui-kit's Icon at the large size. */
  icon?: ReactNode;
  overview: ComponentType;
  parts: PluginPart[];
  catalogCopy?: PluginCatalogCopy;
}
