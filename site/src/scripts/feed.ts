// Reading the site's own update feed, /app/latest.json, for the download button.
// tools/release/feed.mjs writes the feed; feed.test.ts holds the two in step.
// The Mac downloads its disk image, which the feed never names (D-APP-179): it
// sits beside the packed app the feed names, in the same release.

import { releases } from "../links.ts";

export type System = "linux" | "windows" | "macos";

/** The feed's platform name for each system, as feed.mjs's INSTALLERS writes it. */
export const FEED_PLATFORMS: Record<System, string> = {
  linux: "linux-x86_64",
  windows: "windows-x86_64",
  macos: "darwin-aarch64",
};

/** The Mac's packed app, as the feed names it, and its disk image beside it. */
const PACKED = /\.app\.tar\.gz$/;

/** Where every release file is downloaded from. */
export const DOWNLOADS = `${releases}/download/`;

/** The installer's address for a system from the feed, or null. Only an address
 *  among the project's own release files is used. For the Mac, the disk image
 *  beside the feed's packed app. */
export function installerFrom(feed: unknown, system: System): string | null {
  if (typeof feed !== "object" || feed === null) return null;
  const platforms = (feed as { platforms?: unknown }).platforms;
  if (typeof platforms !== "object" || platforms === null) return null;
  const entry = (platforms as Record<string, unknown>)[FEED_PLATFORMS[system]];
  const url = typeof entry === "object" && entry !== null ? (entry as { url?: unknown }).url : undefined;
  if (typeof url !== "string" || !url.startsWith(DOWNLOADS)) return null;
  if (system !== "macos") return url;
  return PACKED.test(url) ? url.replace(PACKED, ".dmg") : null;
}

/** The feed's version, without a leading v, when it looks like one; else null. */
export function feedVersion(feed: unknown): string | null {
  const version = typeof feed === "object" && feed !== null ? (feed as { version?: unknown }).version : undefined;
  return typeof version === "string" && /^v?\d+\.\d+\.\d+(-rc\.\d+)?$/.test(version) ? version.replace(/^v/, "") : null;
}
