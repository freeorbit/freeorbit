import assert from "node:assert/strict";
import { test } from "node:test";

import { chunkStories, coverage, parseReach, parseScreens, placeOf } from "./screenList.mjs";
import { jobsOf, lookStep, migrate, reviewCovers, sessionSteps, shotsFor, splitScreens, STRESS, why } from "./screens.mjs";
import { afterDefer, afterRun } from "./state.mjs";

const SCREENS = `# Screens

| Frame | Stories | Reach | What it shows |
| --- | --- | --- | --- |
| \`dr-overview\` | DR-01 | \`downlink-wait-mixed › go #/plugins/downlink\` | The overview. |
| \`dr-requests-wait\` | DR-09, DR-10 | \`downlink-wait-mixed › go #/plugins/downlink/requests › click "Lumen Ferry"\` | Waiting, a \\| b. |
| \`dr-requests-reply-ai\` | DR-11 | none: needs a model | The AI reply. |

| Frame | Stories | What it shows |
| --- | --- | --- |
| \`gm-old\` | GM-01 | An older table with no Reach. |

## Screens with no frame

| Screen | Reach | Why no frame |
| --- | --- | --- |
| \`downlink-fresh\` | \`downlink-fresh › go #/catalog\` | Where a fresh install opens. |
`;

test("a screens.md gives each screen its stories, reach, and whether it has a frame", () => {
  const rows = parseScreens(SCREENS);
  assert.deepEqual(
    rows.map((row) => [row.name, row.framed]),
    [
      ["dr-overview", true],
      ["dr-requests-wait", true],
      ["dr-requests-reply-ai", true],
      ["gm-old", true],
      ["downlink-fresh", false],
    ],
  );
  assert.deepEqual(rows[1].stories, ["DR-09", "DR-10"]);
  assert.equal(rows[3].reach, undefined, "a table with no Reach column");
});

test("a reach is a scenario, then run steps, and it opens where its first go goes", () => {
  const reach = parseReach(parseScreens(SCREENS)[1].reach);
  assert.deepEqual(reach, { scenario: "downlink-wait-mixed", steps: ["go #/plugins/downlink/requests", 'click "Lumen Ferry"'] });
  assert.equal(placeOf(reach), "downlink|requests");
  assert.equal(placeOf(parseReach("downlink-wait-mixed › go #/plugins/downlink")), "downlink|overview");
  assert.equal(placeOf(parseReach("fresh › go #/settings")), "#/settings");
  assert.equal(parseReach("none: needs a model"), null);
});

test("coverage names a row with no Reach, a Reach with no scenario, and a scenario on no row", () => {
  const problems = coverage(parseScreens(SCREENS), ["downlink-wait-mixed", "downlink-fresh", "gmail-fresh"]);
  assert.deepEqual(problems, [
    "gm-old has no Reach",
    'scenario gmail-fresh is on no screen row; add it under "Screens with no frame"',
  ]);
});

test("a chunk's stories come from its row, and chunk 3 is not chunk 30", () => {
  const order = "| 30. Wait | DR-01, DR-09 | Downlink |\n| 31. Follow up | DR-12 | Downlink |";
  assert.deepEqual(chunkStories("30", ["", order]), ["DR-01", "DR-09"]);
  assert.equal(chunkStories("3", [order]), null);
});

test("a screen is read again when a picture taken now or its frame changed", () => {
  const kept = { "wide-default": "a", "narrow-stress": "b", frame: "f" };
  assert.equal(why(kept, kept), null);
  assert.equal(why({ ...kept, "wide-default": "x" }, kept), "app changed");
  assert.equal(why({ ...kept, frame: "g" }, kept), "frame changed");
  assert.equal(why({ "wide-default": "x", "narrow-stress": "b", frame: "g" }, kept), "both");
  assert.equal(why({ "wide-default": "a", frame: "f" }, kept), null, "a picture not taken now does not count");
  assert.equal(why({ "wide-stress": "s", frame: "f" }, kept), "new", "a picture never taken before");
  assert.equal(why(kept, undefined), "new");
});

test("each ticked viewport is shot as a new install shows it, and stressed when ticked", () => {
  assert.deepEqual(shotsFor([], "light"), ["wide-default"]);
  assert.deepEqual(shotsFor([], "deep"), ["wide-default", "wide-stress", "narrow-default", "narrow-stress"]);
  assert.deepEqual(shotsFor([], null), ["wide-default", "narrow-stress"]);
  assert.deepEqual(shotsFor(["--wide"], "deep"), ["wide-default"], "no stress, only what a new install shows");
  assert.deepEqual(shotsFor(["--narrow", "--stress"], "light"), ["narrow-default", "narrow-stress"]);
  assert.deepEqual(shotsFor(["--wide", "--narrow", "--stress"], "light").length, 4);
  assert.throws(() => shotsFor(["--stress"], "deep"), /needs a viewport/);
});

test("a light run adds its range, and a deep run clears the runs and any deferral", () => {
  const start = { last: "aaaaaaa1", deep: "aaaaaaa1", lightRuns: [], deferred: { count: 0, at: null } };
  const deferred = afterDefer(start, "bbbbbbb2");
  assert.deepEqual(deferred.deferred, { count: 1, at: "bbbbbbb" });
  assert.equal(deferred.last, "aaaaaaa1", "a deferral moves nothing else");
  const light = afterRun(deferred, "light", "ccccccc3");
  assert.deepEqual(light.lightRuns, ["aaaaaaa..ccccccc"]);
  assert.equal(light.deep, "aaaaaaa1");
  assert.deepEqual(light.deferred.count, 0);
  const deep = afterRun(light, "deep", "ddddddd4");
  assert.deepEqual(deep, { last: "ddddddd4", deep: "ddddddd4", lightRuns: [], deferred: { count: 0, at: null } });
});

test("older accepted pictures keep their meaning under the new names", () => {
  assert.deepEqual(migrate({ a: { wide: "w", narrow: "n", frame: "f" } }), { a: { "wide-default": "w", "narrow-stress": "n", frame: "f" } });
});

test("one session walks the Reach once and shoots each look", () => {
  const reach = { scenario: "s", steps: ["go #/a", "click B"] };
  assert.deepEqual(sessionSteps(reach, [null, STRESS], "shot", ["d.png", "s.png"]), [
    "go #/a",
    "click B",
    "shot d.png",
    lookStep(STRESS),
    "wait 300",
    "shot s.png",
  ]);
  assert.deepEqual(sessionSteps(reach, [STRESS], "page", ["s.png"]), ["go #/a", "click B", lookStep(STRESS), "wait 300", "page s.png"]);
});

test("screens split across apps in even lists, in order of scenario", () => {
  const screen = (name, scenario) => ({ name, reach: `\`${scenario} › go #/a\`` });
  const lists = splitScreens([screen("a", "s1"), screen("b", "s1"), screen("c", "s2"), screen("d", "s3"), screen("e", "s1")], 2);
  assert.deepEqual(lists.map((list) => list.map((each) => each.name)), [["a", "b", "e"], ["c", "d"]]);
  assert.deepEqual(splitScreens([screen("a", "s1"), screen("b", "s1"), screen("c", "s1"), screen("d", "s1")], 2).map((list) => list.length), [2, 2]);
  assert.equal(splitScreens([screen("a", "s1")], 4).length, 1);
  assert.equal(jobsOf(["--jobs", "3"]), 3);
  assert.equal(jobsOf([], 8, true), 8);
  assert.equal(jobsOf([], 16, true), 8);
  assert.equal(jobsOf([], 8, false), 1);
  assert.throws(() => jobsOf(["--jobs", "0"]));
});

test("a chunk-end run waits until the code review has run or been deferred at HEAD", () => {
  const ledger = (last, deferred) => `Last reviewed: ${last} on 2026-11-09, diff.\nDeep reviewed: 42c017c on 2026-11-08.\nDeferred: ${deferred}\n`;
  assert.equal(reviewCovers(ledger("3a25687", "none."), "3a25687"), true);
  assert.equal(reviewCovers(ledger("42c017c", "2 times, last at 3a25687 on 2026-11-09."), "3a256870"), true);
  assert.equal(reviewCovers(ledger("42c017c", "2 times, last at f9399b9 on 2026-11-08."), "3a25687"), false);
  assert.equal(reviewCovers(ledger("none", "none."), "3a25687"), false);
});
