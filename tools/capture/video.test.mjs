import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

import { CAPTION_TOKENS, captions, clipFilter, joinGraph, overlayPage, sceneStarts, themeColours, tokenValues, totalLength, vttTime } from "./video.mjs";

const SCENES = [
  { card: "Hello", seconds: 4, caption: ["One", "Two"] },
  { from: "uplink-copying", seconds: 6, words: "moves" },
  { from: "catalog", seconds: 5, label: "Pick one", caption: "Three" },
];

test("each fade overlaps the scene before it, so the video is shorter than its scenes", () => {
  assert.deepEqual(sceneStarts(SCENES, 0.5), [0, 3.5, 9]);
  assert.equal(totalLength(SCENES, 0.5), 14);
});

test("captions share their scene's time, run until the next scene starts, and lead with its label", () => {
  assert.equal(vttTime(83.5), "00:01:23.500");
  assert.equal(
    captions(SCENES, 0.5),
    "WEBVTT\n\n00:00:00.000 --> 00:00:01.750\nOne\n\n00:00:01.750 --> 00:00:03.500\nTwo\n\n00:00:09.000 --> 00:00:14.000\n<c.label>Pick one</c>\nThree\n",
  );
});

test("a long clip plays faster to fit its scene, and a short one holds its last frame", () => {
  assert.match(clipFilter(12, 6), /setpts=\(PTS-STARTPTS\)\*0\.5000/);
  assert.match(clipFilter(4, 6), /setpts=\(PTS-STARTPTS\)\*1\.0000.*tpad=stop_mode=clone:stop_duration=6/);
});

test("the graph lays words over their scene, rising as they fade in, and fades each scene into the next", () => {
  const graph = joinGraph(SCENES, 0.5, [0, 14, 0]);
  // The card is input 0, the clip 1, its words 2, and the shot 3.
  assert.match(graph, /\[0:v\]fps=30,perspective=.*eval=frame/);
  assert.match(graph, /\[1:v\]setpts=\(PTS-STARTPTS\)\*0\.4286.*format=rgba\[b1\]/);
  assert.match(graph, /\[2:v\]format=rgba,fade=t=in:st=0\.3:d=0\.5:alpha=1\[w1\]/);
  assert.match(graph, /\[b1\]\[w1\]overlay=y='14\*pow/);
  assert.match(graph, /\[3:v\]fps=30,perspective=/);
  assert.match(graph, /\[s0\]\[s1\]xfade=transition=fade:duration=0\.5:offset=3\.500\[x1\]/);
  assert.match(graph, /\[x1\]\[s2\]xfade=transition=fade:duration=0\.5:offset=9\.000\[joined\]/);
  assert.match(graph, /fade=t=out:st=13\.600:d=0\.4\[out\]$/);
});

test("two cards in a row dip through black, so their words never overlap", () => {
  const graph = joinGraph([SCENES[0], { card: "Bye", seconds: 3 }, SCENES[2]], 0.5, [0, 0, 0]);
  assert.match(graph, /\[s0\]\[s1\]xfade=transition=fadeblack/);
  assert.match(graph, /\[x1\]\[s2\]xfade=transition=fade:/);
});

test("cards and words take the site's own colours, and escape their text", () => {
  const css = readFileSync(new URL("../../site/src/styles/tokens.css", import.meta.url), "utf8");
  const dark = themeColours(css, "dark");
  assert.match(dark["color-page"], /^#[0-9a-f]{6}$/i);
  assert.notEqual(dark["color-page"], themeColours(css, "light")["color-page"]);
  const { page, count } = overlayPage([{ card: "A & <b>", seconds: 1 }, ...SCENES], dark, "icon.svg");
  assert.equal(count, 3);
  assert.match(page, /A &amp; &lt;b>/);
});

test("the film's words take the caption box from the site's tokens, as the site's player does", () => {
  const css = readFileSync(new URL("../../site/src/styles/tokens.css", import.meta.url), "utf8");
  const tokens = tokenValues(css, CAPTION_TOKENS);
  assert.match(tokens["caption-box"], /^rgb\(/);
  assert.match(tokens["caption-glow"], /var\(--color-accent\)/);
  const { page } = overlayPage([{ from: "catalog", seconds: 1, words: "Hi" }], themeColours(css, "dark"), "icon.svg", tokens);
  assert.match(page, /--caption-box: rgb\(/);
  assert.match(page, /background: var\(--caption-box\)/);
  const site = readFileSync(new URL("../../site/src/styles/sections.css", import.meta.url), "utf8");
  assert.match(site, /background: var\(--caption-box\)/);
  assert.throws(() => tokenValues(css, ["nothing-here"]), /no --nothing-here/);
});

test("every scene in media/videos.json names a shot or a clip in media/shots.json, or is a card", () => {
  const shots = new Set(JSON.parse(readFileSync(new URL("../../media/shots.json", import.meta.url), "utf8")).map((shot) => shot.name));
  const { videos } = JSON.parse(readFileSync(new URL("../../media/videos.json", import.meta.url), "utf8"));
  for (const video of videos) {
    for (const scene of video.scenes) {
      assert.ok(scene.card || shots.has(scene.from), `${video.name}: ${scene.from} is not in media/shots.json`);
      assert.ok(scene.seconds > 0, `${video.name}: a scene needs its seconds`);
    }
  }
});
