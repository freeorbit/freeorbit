#!/usr/bin/env node
// The edit hook of the design system (D-DS-066). Claude Code runs it before an
// Edit or a Write, with the tool call as JSON on stdin. For a UI style, a
// ui-kit piece, or a design frame it answers with where that file's spec is,
// so the edit starts from the spec and not from a guess. For any other file
// it prints nothing. It never blocks an edit.
//
//   echo '{"tool_input":{"file_path":"packages/ui-kit/src/controls/Button/Button.module.css"}}' | node tools/design/spec-reminder.mjs

import { readFileSync } from "node:fs";
import { relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const ROOT = resolve(import.meta.dirname, "../..");

/** What to read before editing `file`, a path from the repo's root, or null when it is no UI file. */
export function reminder(file) {
  const piece = file.match(/^packages\/ui-kit\/src\/(controls|feedback|content|layout)\/([^/]+)\//);
  const rule = "A size, gap, state, or piece the spec lacks is not guessed: add a row to docs/design/gaps.md and ask the designer (D-DS-065). A change to a piece updates its spec in the same change. Then run pnpm design:looks and pnpm design:controls.";
  if (piece) {
    return `Design system: ${piece[2]} is specified in docs/design/pieces/${piece[1]}.md (npx wf doc:find ${piece[2]} docs/design/pieces), its states in docs/design/states.md, its gaps and padding in docs/design/spacing.md. ${rule}`;
  }
  if (/^packages\/ui-kit\/src\/.*\.css$/.test(file)) {
    return `Design system: tokens follow docs/design/theming.md, and sizes docs/design/spacing.md. ${rule}`;
  }
  if (/^apps\/desktop\/src\/shell\/.*\.css$/.test(file)) {
    return `Design system: the shell's pieces are specified in docs/design/pieces/shell.md. ${rule}`;
  }
  if (/^(apps\/desktop\/src|plugins\/[^/]+\/ui\/src)\/.*\.css$/.test(file)) {
    return `Design system: a page style places ui-kit pieces and draws none of its own. Each piece is in docs/design/pieces/, and each gap in docs/design/spacing.md. ${rule}`;
  }
  if (/^docs\/design\/frames\/(shared\/(kit\.css|pages\.css|pieces\.html)$|app\/gallery\/)/.test(file)) {
    return "Design system: this file is generated. Change the piece's or page's own style file, or the samples in apps/desktop/src/gallery, then run pnpm design:kit and pnpm design:pieces (docs/design/frames.md).";
  }
  if (/^docs\/design\/frames\/.*\.(html|css)$/.test(file)) {
    return `Design system: a frame is built from the pieces in docs/design/pieces/, in the states docs/design/states.md lists, with the gaps in docs/design/spacing.md. ${rule}`;
  }
  return null;
}

function main() {
  let input;
  try {
    input = JSON.parse(readFileSync(0, "utf8"));
  } catch {
    return;
  }
  const path = input?.tool_input?.file_path;
  if (typeof path !== "string") return;
  const text = reminder(relative(ROOT, resolve(ROOT, path)));
  if (text) console.log(JSON.stringify({ hookSpecificOutput: { hookEventName: "PreToolUse", additionalContext: text } }));
}

if (process.argv[1] === fileURLToPath(import.meta.url)) main();
