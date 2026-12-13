import assert from "node:assert/strict";
import { test } from "node:test";

import { RELEASES, released } from "../../../tools/release/feed.mjs";
import { DOWNLOADS, FEED_PLATFORMS, feedVersion, installerFrom } from "./feed.ts";

const feed = {
  version: "0.2.0",
  platforms: {
    "linux-x86_64": { url: `${DOWNLOADS}v0.2.0/Freeorbit_0.2.0_amd64.AppImage`, signature: "s" },
    "windows-x86_64": { url: `${DOWNLOADS}v0.2.0/Freeorbit_0.2.0_x64-setup.exe`, signature: "s" },
    "darwin-aarch64": { url: `${DOWNLOADS}v0.2.0/Freeorbit_0.2.0_aarch64.app.tar.gz`, signature: "s" },
  },
};

test("the site reads the platform names and address the release tools write (MOD-350)", () => {
  const written = (released(true) as { platform: string }[]).map((i) => i.platform).sort();
  assert.deepEqual(Object.values(FEED_PLATFORMS).sort(), written);
  assert.equal(DOWNLOADS, `${RELEASES}/`);
});

test("each system gets its own installer from the feed", () => {
  assert.match(installerFrom(feed, "linux") ?? "", /\.AppImage$/);
  assert.match(installerFrom(feed, "windows") ?? "", /-setup\.exe$/);
});

test("the Mac gets the disk image beside the feed's packed app (D-APP-179)", () => {
  assert.equal(installerFrom(feed, "macos"), `${DOWNLOADS}v0.2.0/Freeorbit_0.2.0_aarch64.dmg`);
  const odd = { platforms: { "darwin-aarch64": { url: `${DOWNLOADS}v0.2.0/Freeorbit.zip` } } };
  assert.equal(installerFrom(odd, "macos"), null);
});

test("an address off the project's releases, or a missing entry, gives nothing (TEST-068)", () => {
  const elsewhere = { platforms: { "linux-x86_64": { url: "https://example.com/Freeorbit.AppImage" } } };
  const lookalike = { platforms: { "linux-x86_64": { url: "https://github.com/freeorbit/freeorbit/releases/download.evil/x" } } };
  assert.equal(installerFrom(elsewhere, "linux"), null);
  assert.equal(installerFrom(lookalike, "linux"), null);
  assert.equal(installerFrom({ platforms: {} }, "windows"), null);
  assert.equal(installerFrom({ platforms: { "linux-x86_64": { url: 42 } } }, "linux"), null);
  assert.equal(installerFrom(null, "linux"), null);
  assert.equal(installerFrom("nope", "linux"), null);
});

test("the version shows only when it looks like one", () => {
  assert.equal(feedVersion(feed), "0.2.0");
  assert.equal(feedVersion({ version: "v1.0.0-rc.2" }), "1.0.0-rc.2");
  assert.equal(feedVersion({ version: "<b>1</b>" }), null);
  assert.equal(feedVersion({}), null);
});
