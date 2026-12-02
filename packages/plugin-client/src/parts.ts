/** A part's address inside the app, for a link. */
export function partHref(pluginId: string, part: string): string {
  return `#/plugins/${pluginId}/${part}`;
}

/** Go to one part of a plugin. */
export function openPart(pluginId: string, part: string): void {
  window.location.hash = partHref(pluginId, part);
}

/** A plugin's overview address, for a page header's link back (ARCH-014). */
export function pluginHref(pluginId: string): string {
  return `#/plugins/${pluginId}`;
}

/** Go to a plugin's overview. */
export function openPlugin(pluginId: string): void {
  window.location.hash = pluginHref(pluginId);
}

/** Go to one section of the app's Settings, such as `assistant` (ARCH-014). */
export function openSettings(section: string): void {
  window.location.hash = `#/settings/${section}`;
}
