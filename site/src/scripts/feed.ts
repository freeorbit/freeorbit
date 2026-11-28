// Reading the site's own update feed, /app/latest.json, for the download button.
// tools/release/feed.mjs writes the feed; feed.test.ts holds the two in step.

import { releases } from "../links.ts";

export type System = "linux" | "windows";

/** The feed's platform name for each system, as feed.mjs's INSTALLERS writes it. */
export const FEED_PLATFORMS: Record<System, string> = {
  linux: "linux-x86_64",
  windows: "windows-x86_64",
};

/** Where every release file is downloaded from. */
export const DOWNLOADS = `${releases}/download/`;

/** The installer's address for a system from the feed, or null. Only an address
 *  among the project's own release files is used. */
export function installerFrom(feed: unknown, system: System): string | null {
  if (typeof feed !== "object" || feed === null) return null;
  const platforms = (feed as { platforms?: unknown }).platforms;
  if (typeof platforms !== "object" || platforms === null) return null;
  const entry = (platforms as Record<string, unknown>)[FEED_PLATFORMS[system]];
  const url = typeof entry === "object" && entry !== null ? (entry as { url?: unknown }).url : undefined;
  return typeof url === "string" && url.startsWith(DOWNLOADS) ? url : null;
}

/** The feed's version, without a leading v, when it looks like one; else null. */
export function feedVersion(feed: unknown): string | null {
  const version = typeof feed === "object" && feed !== null ? (feed as { version?: unknown }).version : undefined;
  return typeof version === "string" && /^v?\d+\.\d+\.\d+(-rc\.\d+)?$/.test(version) ? version.replace(/^v/, "") : null;
}
