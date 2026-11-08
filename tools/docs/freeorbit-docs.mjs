// Freeorbit's own doc checks and facts, loaded by the workflow kit's `wf doc:check`
// and `wf doc:facts` through `extensions` in .workflow/config.json. They cover the
// design frames: each frame's row in its screen list, its picture, the storyboard,
// and how many frames a run can reach.

import { existsSync } from "node:fs";
import { join } from "node:path";

import { parseScreens, reachCounts, reachLine } from "../../.claude/skills/screen-review/scripts/screenList.mjs";
import { sectionFolder } from "freeorbit-workflow/lib/design/frames.mjs";
import { frames as framesIn, screenLists, storyboard, storyboardPath } from "freeorbit-workflow/lib/design/storyboard.mjs";

/** Frames with no row in their area's screen list, rows with no frame, and a stale storyboard. */
export function checks({ root, config, tracked, files }) {
  const problems = [];
  for (const [area, list] of screenLists(config, tracked)) {
    const paths = tracked.filter((path) => path.startsWith(`docs/design/frames/${area}/`) && path.endsWith(".html"));
    const frames = paths.map((path) => path.split("/").pop().replace(".html", ""));
    // Only Frame tables name frames; a "Screen" table lists test states with no frame.
    const listed = framesIn(files(list));
    const rows = listed.map((row) => row.frame);
    // A frame and its picture sit in the folder of their screen-list section.
    for (const row of listed) {
      const folder = `docs/design/frames/${area}/${sectionFolder(row.section)}/`;
      const path = paths.find((each) => each.endsWith(`/${row.frame}.html`));
      if (path && !path.startsWith(folder)) problems.push(`${path}: belongs in ${folder}, under its section "${row.section}"`);
      const png = `docs/design/review/${area}/${sectionFolder(row.section)}/${row.frame}.png`;
      if (path && !tracked.includes(png)) problems.push(`${png}: missing, run pnpm design:render ${row.frame}`);
    }
    for (const frame of frames) if (!rows.includes(frame)) problems.push(`${list}: no row for ${frame}`);
    for (const row of rows) if (!frames.includes(row)) problems.push(`${list}: no frame ${row}`);
    const board = storyboardPath(config, area);
    if (!existsSync(join(root, board)) || files(board) !== storyboard(config, area, list, files(list))) {
      problems.push(`${board}: out of date, run pnpm design:storyboard`);
    }
  }
  return problems;
}

/** How many frames a run reaches. Unreached frames are a debt each open chunk owns, so it shows at every chunk start. */
export function status({ config, tracked, files }) {
  const screens = screenLists(config, tracked).flatMap(([, path]) => parseScreens(files(path), path));
  return screens.length ? [`  Screens: ${reachLine(reachCounts(screens))}`] : [];
}
