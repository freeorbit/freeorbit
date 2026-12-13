// The shipped app holds no test-data crate (D-APP-186). Reads the desktop
// app's normal dependency tree, for every target, and fails on a crate whose
// name marks it as test data or scenario tests. Releases leave the generator
// out only because nothing shipped depends on it; this keeps that true. It
// reads the repo's shape, not any one feature.

import { spawnSync } from "node:child_process";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

/** The crate the release builds. */
export const SHIPPED = "freeorbit-desktop";

/** True for a crate that must never be in the shipped app. */
export function isTestOnly(name) {
  return name.startsWith("freeorbit-testdata") || name.endsWith("-scenario-tests");
}

/** The test-only crates among `cargo tree --prefix none -f {p}` lines, each once, sorted. */
export function testOnlyIn(treeLines) {
  const names = treeLines
    .map((line) => line.trim().split(/\s+/)[0])
    .filter((name) => name && isTestOnly(name));
  return [...new Set(names)].sort();
}

function main() {
  const root = join(dirname(fileURLToPath(import.meta.url)), "..", "..");
  const run = spawnSync(
    "cargo",
    ["tree", "-e", "normal", "-p", SHIPPED, "--target", "all", "--prefix", "none", "-f", "{p}"],
    { cwd: root, encoding: "utf8" },
  );
  if (run.status !== 0) {
    console.error(run.stderr);
    process.exit(1);
  }
  const found = testOnlyIn(run.stdout.split("\n"));
  if (found.length > 0) {
    console.error(`${SHIPPED} depends on test-only crates (D-APP-186): ${found.join(", ")}`);
    process.exit(1);
  }
  console.log(`${SHIPPED} holds no test-data crate.`);
}

if (process.argv[1] === fileURLToPath(import.meta.url)) main();
