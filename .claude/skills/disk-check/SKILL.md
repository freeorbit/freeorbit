---
name: disk-check
description: >-
  Checks free disk space in a second, and when less than 10 GB is free, cleans
  only leftovers from this project: test output, then incremental build data,
  then week-old build files. Nothing needs downloading again. Use before a Rust
  build in a new worktree, before downloading a model or other large file, at
  chunk start, when a build fails with "No space left on device", or when the
  user mentions disk space or cleaning up.
---

# Disk check

Run the script. It prints the free space and stops there when there is enough.

```bash
.claude/skills/disk-check/scripts/check.sh              # clean if under 10 GB
.claude/skills/disk-check/scripts/check.sh 25           # another minimum, in GB
.claude/skills/disk-check/scripts/check.sh --dry-run 25 # say what it would do
```

Each step runs only if the disk is still short.

| Step | Removes | Cost |
| --- | --- | --- |
| 1 | `.cache/view`, `target/testdata`, `target/ai-real`, `target/tmp`, and `/tmp/dealphabet-agent` when the test app is stopped | None |
| 2 | `target/*/incremental` | The next build is slower |
| 3 | Files in `target/debug/deps` untouched for a week | Cargo rebuilds what it still needs |

Steps 2 and 3 wait while a build is running. An exit code of 1 means the disk is still short, or a build was running.

It never touches `node_modules`, `~/.cargo`, the pnpm store, anything git tracks, or the user's real data folder, so no step needs a download.

If it ends still short, tell Ken what is largest and ask. Do not run `cargo clean` or delete anything else to get past it.
