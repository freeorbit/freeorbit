// The Rust tests a change touches (CS-TEST, fast first): the test binaries of
// each workspace package with a changed file since the branch's merge-base
// with the base branch, committed or not, and of every workspace package
// that depends on one, so a plugin change runs its test data's scenarios too
// (D-APP-075). It builds with the same
// `cargo test --workspace --no-run` as the full check, so no second set of
// build files is made, then runs only those binaries, each from its package
// folder as cargo does. The full check runs the whole suite in `rust tests`.

import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { dirname, join, relative, sep } from "node:path";
import { fileURLToPath } from "node:url";

/** Files that change every package's build: all packages' tests run. */
const EVERYTHING = ["Cargo.toml", "Cargo.lock", "rust-toolchain.toml", ".cargo/config.toml"];

/**
 * The packages whose tests a change touches, from changed paths and the
 * workspace's packages ({ name, dir }, dir relative to the root). A file
 * belongs to the package whose folder holds it most closely.
 */
export function touchedPackages(files, packages) {
  if (files.some((file) => EVERYTHING.includes(file))) return packages.map((p) => p.name).sort();
  const byDepth = [...packages].sort((a, b) => b.dir.length - a.dir.length);
  const touched = new Set();
  for (const file of files) {
    const owner = byDepth.find((p) => file === p.dir || file.startsWith(`${p.dir}/`));
    if (owner) touched.add(owner.name);
  }
  return [...touched].sort();
}

/**
 * The touched packages and every workspace package that depends on one,
 * directly or not, through a normal, build, or dev dependency. Each package
 * is { name, deps }, deps naming the packages it depends on.
 */
export function withDependents(touched, packages) {
  const out = new Set(touched);
  let grew = true;
  while (grew) {
    grew = false;
    for (const p of packages) {
      if (!out.has(p.name) && (p.deps ?? []).some((dep) => out.has(dep))) {
        out.add(p.name);
        grew = true;
      }
    }
  }
  return [...out].sort();
}

/**
 * True when a `wf check --all` started this run, so the full suite runs in
 * `rust tests` and this step need not repeat it. The kit tells a step
 * nothing, so this reads the parent processes' arguments where /proc has
 * them, and answers false elsewhere.
 */
export function underFullCheck(pid = process.ppid, read = readProc) {
  for (let hops = 0; pid > 1 && hops < 8; hops += 1) {
    const args = read(pid);
    if (args === null) return false;
    if (args.cmdline.includes("check") && args.cmdline.includes("--all")) return true;
    pid = args.parent;
  }
  return false;
}

function readProc(pid) {
  try {
    const cmdline = readFileSync(`/proc/${pid}/cmdline`, "utf8").split("\0");
    const stat = readFileSync(`/proc/${pid}/stat`, "utf8");
    const parent = Number(stat.slice(stat.lastIndexOf(")") + 2).split(" ")[1]);
    return { cmdline, parent };
  } catch {
    return null;
  }
}

function git(root, ...args) {
  return spawnSync("git", args, { cwd: root, encoding: "utf8" });
}

/** Changed paths since the merge-base with the base branch, committed or not, or null. */
export function changedFiles(root, base) {
  const remote = git(root, "rev-parse", "--verify", "--quiet", `origin/${base}`).status === 0;
  const mergeBase = git(root, "merge-base", "HEAD", remote ? `origin/${base}` : base).stdout.trim();
  if (!mergeBase) return null;
  // A git call that fails means "not known", so every package runs (SEC-090).
  const diff = git(root, "diff", "--name-only", mergeBase);
  const others = git(root, "ls-files", "--others", "--exclude-standard");
  if (diff.status !== 0 || others.status !== 0) return null;
  const list = (out) => out.split("\n").filter(Boolean);
  return [...new Set([...list(diff.stdout), ...list(others.stdout)])];
}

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

function main() {
  const root = join(dirname(fileURLToPath(import.meta.url)), "..", "..");
  if (underFullCheck()) {
    console.log("The full check runs every Rust test in `rust tests`, so this step runs none.");
    return 0;
  }
  const config = JSON.parse(readFileSync(join(root, ".workflow", "config.json"), "utf8"));
  const files = changedFiles(root, config.design?.base ?? "main");
  const { packages, binaries } = build(root);
  if (binaries === null) return 1;
  const touched =
    files === null ? packages.map((p) => p.name) : withDependents(touchedPackages(files, packages), packages);
  if (touched.length === 0) {
    console.log("No Rust package changed, so no Rust tests run.");
    return 0;
  }
  console.log(`Tests of: ${touched.join(", ")}`);
  let failed = 0;
  for (const binary of binaries.filter((b) => touched.includes(b.package))) {
    console.log(`\n     Running ${binary.package} ${binary.kind} ${binary.name}`);
    const run = spawnSync(binary.executable, [], {
      cwd: binary.dir,
      env: { ...process.env, CARGO_MANIFEST_DIR: binary.dir },
      stdio: "inherit",
    });
    if (run.status !== 0) failed += 1;
  }
  return failed === 0 ? 0 : 1;
}

if (process.argv[1] && fileURLToPath(import.meta.url) === process.argv[1]) process.exit(main());
