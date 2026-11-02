import type { JourneyPlace, PluginSummary_Serialize as PluginSummary } from "@dealphabet/plugin-client";

import type { PermissionLine } from "../permissionLines.ts";

/** Whether a line shows as declined: picked here, or declined at install for an AI action. */
export function lineDeclined(plugin: PluginSummary, line: PermissionLine, declined: Set<string>): boolean {
  return (
    declined.has(line.id) ||
    (plugin.installed && line.optional && plugin.declined_ai_actions.includes(line.id.slice("ai:".length)))
  );
}

/** Where the move stands, for the Your move box. `partLabel` names a part of the plugin. */
export function moveDetail(
  place: JourneyPlace | null,
  pluginId: string,
  partLabel: (part: string) => string | undefined,
): string {
  if (!place || place.pluginId !== pluginId) return "Not started.";
  if (place.part === "") return "Left off on the overview.";
  const where = partLabel(place.part) ?? place.part;
  return place.item ? `Left off on ${where}, at ${place.item}.` : `Left off on ${where}.`;
}

/** The line under a plugin's name in the list. */
export function pluginNote(plugin: PluginSummary, place: JourneyPlace | null): string {
  if (plugin.new_lines.length > 0) return "Needs your OK. Your data is kept.";
  if (plugin.installed && !plugin.enabled) return "Turned off. Your data is kept.";
  if (place?.pluginId === plugin.manifest.id) return "Your move is in progress.";
  return plugin.manifest.summary;
}
