// The pure subpath, so this file runs in node tests too.
import { openPart } from "@freeorbit/plugin-client/parts";


// The overview names a company on its buttons, so the Requests page has to
// open on that company. Part links carry no query, so the key waits here
// until the page takes it once (MOD-062).
let next: string | null = null;

/** Open the plugin's Requests page, on this row's key when there is one. */
export function openRequests(pluginId: string, key?: string | null): void {
  next = key ?? null;
  openPart(pluginId, "requests");
}

/** The key the page was opened for, once. */
export function takeOpening(): string | null {
  const key = next;
  next = null;
  return key;
}
