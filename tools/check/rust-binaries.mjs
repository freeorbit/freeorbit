// The workspace's Rust test binaries, shared by the test steps (37l): the
// build that lists them, how one is launched as cargo does, its label in
// `.cache/test-times.json`, and how many run at once.

import { spawnSync } from "node:child_process";
import { availableParallelism } from "node:os";
import { dirname, join, relative, sep } from "node:path";

/** The workspace's packages, and the test binaries the build made, from cargo's JSON. */
export function build(root) {
  const metadata = spawnSync("cargo", ["metadata", "--no-deps", "--format-version", "1"], {
    cwd: root,
    encoding: "utf8",
    maxBuffer: 1 << 28,
  });
  if (metadata.status !== 0) throw new Error(metadata.stderr);
  const packages = JSON.parse(metadata.stdout).packages.map((p) => ({
    name: p.name,
    dir: relative(root, dirname(p.manifest_path)).split(sep).join("/"),
    deps: p.dependencies.map((d) => d.name),
  }));
  const made = spawnSync("cargo", ["test", "--workspace", "--no-run", "--message-format=json-render-diagnostics"], {
    cwd: root,
    encoding: "utf8",
    stdio: ["ignore", "pipe", "inherit"],
    maxBuffer: 1 << 30,
  });
  if (made.status !== 0) return { packages, binaries: null };
  const binaries = [];
  for (const line of made.stdout.split("\n")) {
    if (!line.startsWith("{")) continue;
    const message = JSON.parse(line);
    if (message.reason !== "compiler-artifact" || !message.executable || !message.profile.test) continue;
    binaries.push({
      name: message.target.name,
      kind: message.target.kind[0],
      executable: message.executable,
      dir: dirname(message.manifest_path),
      package: packages.find((p) => join(root, p.dir) === dirname(message.manifest_path))?.name,
    });
  }
  return { packages, binaries };
}

/** A binary's label, as `.cache/test-times.json` names it. */
export function label(binary) {
  return `${binary.package} ${binary.name}`;
}

/** How a binary is launched, as cargo does: from its package folder. */
export function launchOptions(binary, env = {}) {
  return { cwd: binary.dir, env: { ...process.env, CARGO_MANIFEST_DIR: binary.dir, ...env } };
}

/** Binaries at once, by default. Each runs its tests on every CPU itself. */
export function defaultJobs(cpus = availableParallelism()) {
  return Math.max(1, Math.min(4, cpus));
}

/** Binaries at once: `FREEORBIT_TEST_JOBS`, or the default. */
export function jobs(env = process.env) {
  return Number(env.FREEORBIT_TEST_JOBS) || defaultJobs();
}
