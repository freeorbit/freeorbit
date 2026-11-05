import { openPart } from "@freeorbit/plugin-client";

import { PLUGIN } from "../../plugin.ts";

// The overview names a company on its buttons, so the Requests page has to
// open on that company. Part links carry no query, so the key waits here
// until the page takes it once (MOD-062).
let next: string | null = null;

/** Open the Requests page, on this row's key when there is one. */
export function openRequests(key?: string | null): void {
  next = key ?? null;
  openPart(PLUGIN, "requests");
}

/** The key the page was opened for, once. */
export function takeOpening(): string | null {
  const key = next;
  next = null;
  return key;
}
