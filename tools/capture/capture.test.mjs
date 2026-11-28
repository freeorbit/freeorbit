import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

import { encodeArgs, freeDisplay, grabArgs, MANIFEST, parseReach, plan, themeScript } from "./capture.mjs";

const SHOT = { name: "catalog", kind: "shot", size: "1200x760", reach: 'gmail-fresh › go #/catalog › click "Turn off"' };
const CLIP = { name: "copying", kind: "clip", size: "800x560", themes: ["light"], reach: "gmail-live › go #/plugins/uplink/move", then: ["wait 500"] };

test("a Reach splits into its scenario and run steps, and must open a page first", () => {
  assert.deepEqual(parseReach(SHOT.reach), { scenario: "gmail-fresh", steps: ["go #/catalog", 'click "Turn off"'] });
  assert.throws(() => parseReach("go #/catalog"), /scenario name/);
  assert.throws(() => parseReach('gmail-fresh › click "Turn off"'), /go #\//);
  assert.deepEqual(parseReach("first-run"), { scenario: "first-run", steps: [] });
});

test("each entry becomes one job a theme, a shot as PNG and a clip as MP4", () => {
  const jobs = plan([SHOT, CLIP]);
  assert.deepEqual(
    jobs.map((job) => job.file),
    ["media/catalog-light.png", "media/catalog-dark.png", "media/copying-light.mp4"],
  );
  assert.deepEqual(jobs[2].then, ["wait 500"]);
  assert.deepEqual(plan([SHOT, CLIP], ["copying"]).length, 1);
});

test("a bad entry or an unknown name is refused before anything starts", () => {
  assert.throws(() => plan([SHOT], ["nope"]), /has no nope/);
  assert.throws(() => plan([{ ...SHOT, kind: "gif" }]), /shot or clip/);
  assert.throws(() => plan([{ ...SHOT, size: "big" }]), /WIDTHxHEIGHT/);
  assert.throws(() => plan([{ ...SHOT, themes: ["sepia"] }]), /not sepia/);
  assert.throws(() => plan([{ ...SHOT, name: "Catalog Shot" }]), /lowercase/);
});

test("the display is the first free one from :90", () => {
  assert.equal(freeDisplay(["X0", "X1"]), 90);
  assert.equal(freeDisplay(["X0", "X90", "X91"]), 92);
});

test("ffmpeg grabs the window's corner with no cursor, and encodes clips for a README", () => {
  const shot = grabArgs(91, "1200x760", "a.png", false);
  assert.ok(shot.includes("-draw_mouse") && shot[shot.indexOf("-draw_mouse") + 1] === "0");
  assert.deepEqual(shot.slice(-5), ["-i", ":91", "-frames:v", "1", "a.png"]);
  assert.ok(grabArgs(91, "1200x760", "a.mkv", true).includes("-framerate"));
  const encode = encodeArgs("a.mkv", "a.mp4");
  for (const flag of ["yuv420p", "+faststart", "-an"]) assert.ok(encode.includes(flag), flag);
});

test("the theme is set through the app's own command, keeping the accent", () => {
  assert.match(themeScript("dark"), /invoke\('set_appearance', \{ appearance: 'dark', accent: document\.documentElement\.dataset\.accent/);
  assert.match(themeScript("dark"), /location\.reload\(\)/);
});

test("the committed shot list plans without error", () => {
  const manifest = JSON.parse(readFileSync(new URL(`../../${MANIFEST}`, import.meta.url), "utf8"));
  assert.ok(plan(manifest).length > 0);
});
