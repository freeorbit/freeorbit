import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

import { clipNotes, encodeArgs, freeDisplay, grabArgs, MANIFEST, parseReach, plan, speedFilter, stillStretches, themeScript } from "./capture.mjs";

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

test("a still stretch of 1.5 seconds or more is found, one at the end running to the end", () => {
  const log = ["[freezedetect] freeze_start: 0", "freeze_duration: 0.8", "freeze_end: 0.8", "freeze_start: 2.5", "freeze_end: 8.3", "freeze_start: 9"].join("\n");
  assert.deepEqual(stillStretches(log, 14), [[2.5, 8.3], [9, 14]]);
  assert.deepEqual(stillStretches("", 14), []);
});

test("a still stretch keeps its first 1.5 seconds and plays the rest six times faster", () => {
  assert.equal(speedFilter([], 14), null);
  const filter = speedFilter([[2.5, 8.3]], 14);
  assert.match(filter, /\[0:v\]trim=start=0:end=4,setpts=\(PTS-STARTPTS\)\/1\[p0\]/);
  assert.match(filter, /trim=start=4:end=8.3,setpts=\(PTS-STARTPTS\)\/6\[p1\]/);
  assert.match(filter, /trim=start=8.3:end=14,.*\[p2\];\[p0\]\[p1\]\[p2\]concat=n=3:v=1:a=0\[out\]$/);
  assert.deepEqual(encodeArgs("a.mkv", "a.mp4", filter).slice(5, 9), ["-filter_complex", filter, "-map", "[out]"]);
});

test("a clip's size is always said, with a warning over the site's budget or the README's limit", () => {
  assert.deepEqual(clipNotes("media/a.mp4", 139 * 1024), ["media/a.mp4: 139 KB"]);
  assert.match(clipNotes("media/a.mp4", 200 * 1024)[1], /over the site's 150 KB/);
  assert.match(clipNotes("media/a.mp4", 11 * 1024 * 1024)[1], /over 10 MB/);
});
