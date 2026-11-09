#!/usr/bin/env node
// Every check, in order, with one line each. A failure's output is saved under
// .cache/check/, and its last lines are shown. `pnpm check` leaves out the Rust
// tests, for use while working; `pnpm check --all` runs them too, at chunk end,
// before a pull request, and before a release tag.

import { spawnSync } from "node:child_process";
import { mkdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const ROOT = join(dirname(fileURLToPath(import.meta.url)), "../..");
const LOGS = join(ROOT, ".cache/check");
const TAIL_LINES = 30;

const STEPS = [
  { name: "format", command: "cargo fmt --check" },
  { name: "lint", command: "cargo clippy --workspace --all-targets -- -D warnings" },
  { name: "rust tests", command: "cargo test --workspace", slow: true },
  { name: "build", command: "pnpm -r build" },
  { name: "ui tests", command: "pnpm ui:test" },
  { name: "agents", command: "pnpm ai:check" },
  { name: "docs", command: "pnpm doc:check" },
  { name: "version", command: "pnpm release:version check" },
  { name: "tools", command: "pnpm tools:test" },
  { name: "screen list", command: "pnpm --silent screens --check" },
  { name: "github files", command: "npx wf github check" },
  { name: "controls", command: "pnpm --silent design:controls" },
  { name: "look values", command: "pnpm --silent design:looks" },
];

/** The steps to run: all of them with `--all`, or else the quick ones. */
export function chosen(args) {
  return args.includes("--all") ? STEPS : STEPS.filter((step) => !step.slow);
}

/** How many tests passed, from Cargo's or Node's output. Null when it names none. */
export function passed(output) {
  const cargo = [...output.matchAll(/test result: \w+\. (\d+) passed/g)];
  if (cargo.length > 0) return cargo.reduce((sum, match) => sum + Number(match[1]), 0);
  const node = output.match(/^ℹ pass (\d+)/m);
  return node ? Number(node[1]) : null;
}

/** One finished step as a line. */
export function line(name, ok, seconds, count) {
  const tests = count === null ? "" : `, ${count} passed`;
  return `${ok ? "ok  " : "FAIL"} ${name} (${seconds}s${tests})`;
}

function run(step) {
  const started = Date.now();
  const result = spawnSync(step.command, { cwd: ROOT, shell: true, encoding: "utf8", maxBuffer: 1 << 30 });
  const output = `${result.stdout ?? ""}${result.stderr ?? ""}`;
  writeFileSync(join(LOGS, `${step.name.replace(" ", "-")}.log`), output);
  return { ok: result.status === 0, output, seconds: Math.round((Date.now() - started) / 1000) };
}

function main() {
  mkdirSync(LOGS, { recursive: true });
  const failed = [];
  for (const step of chosen(process.argv.slice(2))) {
    const { ok, output, seconds } = run(step);
    console.log(line(step.name, ok, seconds, passed(output)));
    if (!ok) {
      failed.push(step.name);
      console.log(output.trimEnd().split("\n").slice(-TAIL_LINES).join("\n"));
    }
  }
  const all = process.argv.includes("--all");
  if (!all) console.log("skip rust tests: run `cargo test -p <crate>` for the change, and `pnpm check --all` at chunk end");
  const passedAll = all ? "All checks passed." : "Quick checks passed.";
  console.log(failed.length === 0 ? passedAll : `Failed: ${failed.join(", ")}.`);
  process.exit(failed.length === 0 ? 0 : 1);
}

if (process.argv[1] === fileURLToPath(import.meta.url)) main();
