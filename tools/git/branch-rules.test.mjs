import assert from "node:assert/strict";
import { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";

import { areas, isProtected, nameProblem, pluginIds, pushProblems } from "./branch-rules.mjs";

const known = areas(["uplink", "downlink"]);

test("main and release lines are protected, and other release branches are not", () => {
  assert.equal(isProtected("main"), true);
  assert.equal(isProtected("release/0.2"), true);
  assert.equal(isProtected("release/feed-notes"), false);
});

test("a branch is an area and a hyphenated slug", () => {
  assert.equal(nameProblem("uplink/chunk-21-scan", known), "");
  assert.equal(nameProblem("release/feed-notes", known), "");
  assert.match(nameProblem("downlink-frames", known), /not <area>\/<slug>/);
  assert.match(nameProblem("claude/fix", known), /not an area/);
  assert.match(nameProblem("app/Fix_Thing", known), /lowercase/);
  assert.match(nameProblem("app/a/b", known), /not <area>\/<slug>/);
  assert.match(nameProblem(`app/${"a".repeat(41)}`, known), /longer than 40/);
});

test("a push to main is refused, a tag push is not, and a badly named branch is named", () => {
  const sha = "0".repeat(40);
  const lines = [
    `refs/heads/main ${sha} refs/heads/main ${sha}`,
    `refs/tags/v0.2.0 ${sha} refs/tags/v0.2.0 ${sha}`,
    `refs/heads/x ${sha} refs/heads/workflow/branch-rules ${sha}`,
    `refs/heads/y ${sha} refs/heads/temp ${sha}`,
  ];
  const problems = pushProblems(lines, known);
  assert.equal(problems.length, 2);
  assert.match(problems[0], /main takes changes only through a pull request/);
  assert.match(problems[1], /"temp"/);
});

test("a plugin with docs but no code yet is an area, and each id counts once", () => {
  const root = mkdtempSync(join(tmpdir(), "branch-rules-"));
  try {
    mkdirSync(join(root, "plugins/uplink"), { recursive: true });
    mkdirSync(join(root, "docs/plugins/uplink"), { recursive: true });
    mkdirSync(join(root, "docs/plugins/downlink"), { recursive: true });
    assert.deepEqual(pluginIds(root), ["downlink", "uplink"]);
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});
