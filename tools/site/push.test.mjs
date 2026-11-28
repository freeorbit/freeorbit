import { test } from "node:test";
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { push } from "./push.mjs";

const git = (dir, ...args) => execFileSync("git", ["-C", dir, ...args], { encoding: "utf8" }).trim();

/** A bare "site repo" with one commit, and two clones of it. */
function repos() {
  const root = mkdtempSync(join(tmpdir(), "site-push-"));
  const remote = join(root, "remote.git");
  execFileSync("git", ["init", "-q", "--bare", "-b", "main", remote]);
  const seed = join(root, "seed");
  execFileSync("git", ["clone", "-q", remote, seed]);
  git(seed, "config", "user.name", "t");
  git(seed, "config", "user.email", "t@example.com");
  writeFileSync(join(seed, "CNAME"), "freeorbit.org\n");
  git(seed, "add", "-A");
  git(seed, "commit", "-q", "-m", "seed");
  git(seed, "push", "-q", "origin", "main");
  const a = join(root, "a");
  const b = join(root, "b");
  execFileSync("git", ["clone", "-q", remote, a]);
  execFileSync("git", ["clone", "-q", remote, b]);
  return { remote, a, b };
}

test("pushes only the named paths, and says when nothing changed", () => {
  const { remote, a } = repos();
  writeFileSync(join(a, "feed.json"), "{}");
  writeFileSync(join(a, "stray.txt"), "not this");
  assert.equal(push(a, "update: feed", ["feed.json"]), "pushed");
  assert.match(git(remote, "show", "main:feed.json"), /\{\}/);
  assert.throws(() => git(remote, "show", "main:stray.txt"));
  assert.equal(push(a, "again", ["feed.json"]), "unchanged");
});

test("rebases on the other workflow's push and tries again", () => {
  const { remote, a, b } = repos();
  writeFileSync(join(a, "index.html"), "pages");
  push(a, "site: build");
  writeFileSync(join(b, "feed.json"), "{}");
  assert.equal(push(b, "update: feed", ["feed.json"]), "pushed");
  assert.equal(git(remote, "show", "main:index.html"), "pages");
  assert.equal(git(remote, "show", "main:feed.json"), "{}");
  assert.equal(readFileSync(join(b, "index.html"), "utf8"), "pages");
});
