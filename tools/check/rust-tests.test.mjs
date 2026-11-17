import assert from "node:assert/strict";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";

import { defaultJobs, jobs, label } from "./rust-binaries.mjs";
import { lastTimes, order, pool, runAll } from "./rust-tests.mjs";

const bin = (pkg, name = pkg) => ({ package: pkg, name, kind: "lib", executable: "/bin/true", dir: "/" });

test("binaries start slowest first by the last timings, then the untimed by name", () => {
  const times = { "slow slow": 12, "mid mid": 2.5 };
  const names = order([bin("b"), bin("mid"), bin("a"), bin("slow")], times).map((b) => b.package);
  assert.deepEqual(names, ["slow", "mid", "a", "b"]);
});

test("the default runs four at once, or fewer on a smaller computer", () => {
  assert.equal(defaultJobs(8), 4);
  assert.equal(defaultJobs(2), 2);
  assert.equal(defaultJobs(0), 1);
  assert.equal(jobs({ FREEORBIT_TEST_JOBS: "6" }), 6);
});

test("the last timings are read by the label the timing step writes", () => {
  const root = mkdtempSync(join(tmpdir(), "rust-tests-"));
  try {
    assert.deepEqual(lastTimes(root), {});
    mkdirSync(join(root, ".cache"));
    const binaries = [{ binary: label(bin("slow")), seconds: 12, tests: 3 }];
    writeFileSync(join(root, ".cache", "test-times.json"), JSON.stringify({ when: "", binaries, tests: [] }));
    assert.deepEqual(lastTimes(root), { "slow slow": 12 });
    writeFileSync(join(root, ".cache", "test-times.json"), "{}");
    assert.deepEqual(lastTimes(root), {});
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

test("a binary that cannot start counts as failed, with why", async () => {
  const lines = [];
  const failed = await runAll([{ ...bin("gone"), executable: "/no/such/binary" }], { jobs: 1, log: (l) => lines.push(l) });
  assert.equal(failed, 1);
  assert.ok(lines.some((line) => line.includes("ENOENT")));
});

test("the pool never runs more than its limit at once and keeps each result in place", async () => {
  let running = 0;
  let most = 0;
  const results = await pool([30, 10, 20, 5, 15], 2, async (ms) => {
    running += 1;
    most = Math.max(most, running);
    await new Promise((resolve) => setTimeout(resolve, ms));
    running -= 1;
    return ms * 2;
  });
  assert.equal(most, 2);
  assert.deepEqual(results, [60, 20, 40, 10, 30]);
});

test("a failing binary is counted, and each binary's output is printed once", async () => {
  const lines = [];
  const failed = await runAll([bin("ok"), { ...bin("bad"), executable: "/bin/false" }], {
    jobs: 2,
    log: (line) => lines.push(line),
  });
  assert.equal(failed, 1);
  assert.equal(lines.filter((line) => line.includes("Running")).length, 2);
  assert.match(lines.at(-1), /2 test binaries, 2 at once, .*; 1 failed\./);
});
