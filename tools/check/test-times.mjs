// Every Rust test's time (37h): builds the workspace's tests as the full check
// does, runs each test binary with libtest's JSON report and per-test times,
// writes them to .cache/test-times.json, and prints the slowest ten. Per-test
// times are an unstable libtest option, so this run alone sets
// RUSTC_BOOTSTRAP=1; the checks never do. A test over the budget is named as
// a warning, and nothing fails on time.

import { spawnSync } from "node:child_process";
import { mkdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

import { build } from "./rust-changed.mjs";

/** A test slower than this, in seconds, is named as a warning. */
export const BUDGET_SECONDS = 5;

/**
 * Each passed or failed test's time from one binary's libtest JSON lines, as
 * { name, seconds, ok }. Lines that are not JSON, such as a test's own
 * output, are skipped.
 */
export function testTimes(output) {
  const times = [];
  for (const line of output.split("\n")) {
    if (!line.startsWith("{")) continue;
    let event;
    try {
      event = JSON.parse(line);
    } catch {
      continue;
    }
    if (event.type !== "test" || !["ok", "failed"].includes(event.event)) continue;
    if (typeof event.exec_time !== "number") continue;
    times.push({ name: event.name, seconds: event.exec_time, ok: event.event === "ok" });
  }
  return times;
}

/** The slowest `count` tests, and those over `budget` seconds, from every binary's rows. */
export function summary(rows, count = 10, budget = BUDGET_SECONDS) {
  const sorted = [...rows].sort((a, b) => b.seconds - a.seconds);
  return { slowest: sorted.slice(0, count), over: sorted.filter((row) => row.seconds > budget) };
}

function main() {
  const root = join(dirname(fileURLToPath(import.meta.url)), "..", "..");
  const { binaries } = build(root);
  if (binaries === null) return 1;
  const rows = [];
  const perBinary = [];
  let failed = 0;
  for (const binary of binaries) {
    const started = Date.now();
    const run = spawnSync(binary.executable, ["-Z", "unstable-options", "--report-time", "--format", "json"], {
      cwd: binary.dir,
      env: { ...process.env, CARGO_MANIFEST_DIR: binary.dir, RUSTC_BOOTSTRAP: "1" },
      encoding: "utf8",
      maxBuffer: 1 << 28,
    });
    const times = testTimes(run.stdout ?? "").map((row) => ({ ...row, binary: `${binary.package} ${binary.name}` }));
    if (run.status !== 0) failed += 1;
    rows.push(...times);
    perBinary.push({ binary: `${binary.package} ${binary.name}`, seconds: (Date.now() - started) / 1000, tests: times.length });
  }
  const out = join(root, ".cache", "test-times.json");
  mkdirSync(dirname(out), { recursive: true });
  writeFileSync(out, JSON.stringify({ when: new Date().toISOString(), binaries: perBinary, tests: rows }, null, 2));
  const { slowest, over } = summary(rows);
  const total = perBinary.reduce((sum, b) => sum + b.seconds, 0);
  console.log(`${rows.length} tests in ${perBinary.length} binaries, ${total.toFixed(1)} s run one binary at a time.`);
  console.log("\nSlowest ten:");
  for (const row of slowest) console.log(`  ${row.seconds.toFixed(2).padStart(7)} s  ${row.name}  (${row.binary})`);
  if (over.length > 0) console.log(`\nWarning: ${over.length} over ${BUDGET_SECONDS} s. See .cache/test-times.json.`);
  if (failed > 0) console.log(`\n${failed} binaries had failing tests.`);
  return failed === 0 ? 0 : 1;
}

if (process.argv[1] && fileURLToPath(import.meta.url) === process.argv[1]) process.exit(main());
