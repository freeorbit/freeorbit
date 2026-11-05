import assert from "node:assert/strict";
import { test } from "node:test";

import { chunkStories, coverage, parseReach, parseScreens, placeOf } from "./screenList.mjs";
import { why } from "./screens.mjs";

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

test("a screen is read again when its app pictures or its frame changed", () => {
  const kept = { wide: "a", narrow: "b", frame: "f" };
  assert.equal(why(kept, kept), null);
  assert.equal(why({ ...kept, wide: "x" }, kept), "app changed");
  assert.equal(why({ ...kept, frame: "g" }, kept), "frame changed");
  assert.equal(why({ wide: "x", narrow: "b", frame: "g" }, kept), "both");
  assert.equal(why(kept, undefined), "new");
});
