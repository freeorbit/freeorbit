import assert from "node:assert/strict";
import { test } from "node:test";

import { chunkStories, framesForStories, parseReach, parseScreens } from "./frames.mjs";

const SCREENS = `# Screens

| Frame | Stories | Reach | What it shows |
| --- | --- | --- | --- |
| \`dr-overview\` | DR-01 | \`downlink-wait-mixed › go #/plugins/downlink\` | The overview. |
| \`dr-requests-wait\` | DR-09, DR-10 | \`downlink-wait-mixed › go #/plugins/downlink/requests › click "Lumen Ferry"\` | Waiting. |
| \`dr-requests-reply-ai\` | DR-11 | none: needs a model | The AI reply. |

Some words.

| Frame | Stories | What it shows |
| --- | --- | --- |
| \`gm-old\` | GM-01 | An older table. |
`;

test("a screens.md gives each frame its stories and reach", () => {
  const rows = parseScreens(SCREENS);
  assert.deepEqual(
    rows.map((row) => row.name),
    ["dr-overview", "dr-requests-wait", "dr-requests-reply-ai", "gm-old"],
  );
  assert.deepEqual(rows[1].stories, ["DR-09", "DR-10"]);
  assert.equal(rows[3].reach, null, "a table with no Reach column");
});

test("a reach is a scenario, then run steps", () => {
  const rows = parseScreens(SCREENS);
  assert.deepEqual(parseReach(rows[1].reach), {
    scenario: "downlink-wait-mixed",
    steps: ["go #/plugins/downlink/requests", 'click "Lumen Ferry"'],
  });
  assert.equal(parseReach(rows[2].reach), null);
});

test("a chunk picks the frames that share its stories", () => {
  const order = "| Chunk | Stories |\n| --- | --- |\n| 30. Wait | DR-01, DR-09 | Downlink |\n| 31. Follow up | DR-12 | Downlink |";
  const stories = chunkStories("30", ["", order]);
  assert.deepEqual(stories, ["DR-01", "DR-09"]);
  assert.deepEqual(
    framesForStories(parseScreens(SCREENS), stories).map((row) => row.name),
    ["dr-overview", "dr-requests-wait"],
  );
  assert.equal(chunkStories("3", [order]), null, "chunk 3 is not chunk 30");
});
