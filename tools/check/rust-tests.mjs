// Every Rust test, test binaries side by side (37l): builds the workspace's
// tests as `cargo test --workspace --no-run` does, then runs up to `jobs`
// binaries at once, slowest first by the last `pnpm test:times`, each from
// its package folder as cargo does. A binary's output is printed whole when
// it ends, so outputs never mix. Each test binary serves its own stand-in
// model on a free port, so binaries keep apart. No doc-tests run, as the
// workspace has none; `cargo test --workspace --doc` runs them if one is
// written.

import { spawn } from "node:child_process";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

import { build, defaultJobs, jobs, label, launchOptions } from "./rust-binaries.mjs";

/**
 * The binaries in the order to start them: slowest first by the seconds in
 * `times` ({ label: seconds }), then those with no time, by label. The slow
 * ones starting first keeps the run near the slowest binary's time.
 */
export function order(binaries, times = {}) {
  return [...binaries].sort((a, b) => {
    const ta = times[label(a)] ?? -1;
    const tb = times[label(b)] ?? -1;
    return tb - ta || label(a).localeCompare(label(b));
  });
}

/** The last timing step's seconds per binary, or none. */
export function lastTimes(root) {
  try {
    const saved = JSON.parse(readFileSync(join(root, ".cache", "test-times.json"), "utf8"));
    if (!Array.isArray(saved.binaries)) return {};
    return Object.fromEntries(saved.binaries.map((b) => [b.binary, b.seconds]));
  } catch {
    return {};
  }
}

/**
 * Run `items` through `work`, at most `jobs` at once, in order. Resolves to
 * each item's result, in the items' order.
 */
export async function pool(items, jobs, work) {
  const results = new Array(items.length);
  let next = 0;
  async function lane() {
    while (next < items.length) {
      const at = next;
      next += 1;
      results[at] = await work(items[at]);
    }
  }
  await Promise.all(Array.from({ length: Math.min(jobs, items.length) }, lane));
  return results;
}

/** Run one test binary, its output kept: { status, output, seconds }. */
function runBinary(binary, args) {
  return new Promise((resolve) => {
    const started = Date.now();
    const child = spawn(binary.executable, args, { ...launchOptions(binary), stdio: ["ignore", "pipe", "pipe"] });
    const chunks = [];
    child.stdout.on("data", (chunk) => chunks.push(chunk));
    child.stderr.on("data", (chunk) => chunks.push(chunk));
    const done = (status) =>
      resolve({ status, output: Buffer.concat(chunks).toString("utf8"), seconds: (Date.now() - started) / 1000 });
    child.on("error", (err) => {
      chunks.push(Buffer.from(`${err.message}\n`));
      done(1);
    });
    child.on("close", (code, signal) => done(signal ? 1 : code));
  });
}

/**
 * Run the binaries side by side and print each one's output as it ends.
 * Resolves to the number of binaries that failed.
 */
export async function runAll(binaries, { jobs: limit = defaultJobs(), times = {}, args = [], log = console.log } = {}) {
  const started = Date.now();
  const results = await pool(order(binaries, times), limit, async (binary) => {
    const result = await runBinary(binary, args);
    log(`\n     Running ${binary.package} ${binary.kind} ${binary.name} (${result.seconds.toFixed(1)} s)`);
    log(result.output.trimEnd());
    return result;
  });
  const failed = results.filter((r) => r.status !== 0).length;
  const wall = ((Date.now() - started) / 1000).toFixed(1);
  log(`\n${binaries.length} test binaries, ${limit} at once, in ${wall} s; ${failed} failed.`);
  return failed;
}

async function main() {
  const root = join(dirname(fileURLToPath(import.meta.url)), "..", "..");
  const { binaries } = build(root);
  if (binaries === null) return 1;
  const failed = await runAll(binaries, { jobs: jobs(), times: lastTimes(root) });
  return failed === 0 ? 0 : 1;
}

if (process.argv[1] && fileURLToPath(import.meta.url) === process.argv[1]) process.exit(await main());
