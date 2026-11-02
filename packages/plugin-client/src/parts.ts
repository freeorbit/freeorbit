/** A part's address inside the app, for a link. */
export function partHref(pluginId: string, part: string): string {
  return `#/plugins/${pluginId}/${part}`;
}

/** Go to one part of a plugin. */
export function openPart(pluginId: string, part: string): void {
  window.location.hash = partHref(pluginId, part);
}
