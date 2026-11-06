---
name: release
description: >-
  Makes a Freeorbit pre-release or stable release, only when Ken runs it. Asks
  which kind, offers the next version, runs the release checks, then walks the
  prepare pull request, the tag and Build, Sign and stage, and Publish, stopping
  for Ken's yes before each one. Use only when Ken invokes /release.
disable-model-invocation: true
---

# Release

This skill lives only in this project. The runbook it follows is [releasing.md](../../../docs/workflow/releasing.md). Read it whole before the first step.

Only Ken starts this skill. Every push, tag, merge, and workflow run below needs its own yes in a later message, and a yes to one step is not a yes to the next. When a step fails, stop and report it. Do not retry a workflow or delete a draft without asking.

## 1. Choose the version

Ask Ken: pre-release or stable. Then run:

```bash
pnpm release:check next
```

- **Pre-release.** Offer the next pre-release of the open line first. When Ken wants a new line, suggest patch, minor, or major from the notes under `## Unreleased`, with a one-line reason, and let him choose.
  - Below 1.0, a minor line is for new features or anything that breaks, and a patch line for fixes only.
  - The level is chosen here, because a stable version only ever promotes its own pre-release.
- **Stable.** The only choice is to promote the open pre-release line. If `next` lists none, say a pre-release comes first and stop.

## 2. Check

Run `pnpm release:check check <version>`. It prints each fact as OK, WARN, or FAIL.

- **FAIL** stops the release. Show each one with how to fix it, and stop.
  - Notes that break the template fail here. Help Ken write them under `## Unreleased` in the template from `CHANGELOG.md`, in the user's words, on the prepare branch.
- **WARN** goes to Ken, who accepts it or stops.
- **Open questions.** Run `pnpm doc:find "Chunks 19c" docs/log/open-questions.md` and list each item that a release still waits on, such as the update host, a Windows run, or the rename. For a pre-release, Ken accepts each one or stops. For a stable version, each one stops the release until it is resolved.

Then run `pnpm check --all` in the background. A failure stops the release.

## 3. Prepare

Ask once, then on Ken's yes:

1. Start `release/prepare-<version with hyphens>` from `main`, such as `release/prepare-0-2-0-rc-1`.
2. Run `pnpm release:version set <version>`.
3. Notes:
   - **Pre-release.** Leave the notes under `## Unreleased`.
   - **Stable.** Rename `## Unreleased` to `## <version> (YYYY-MM-DD)` with today's date, and start a new empty `## Unreleased` above it.
4. Commit with the `commit` skill, as `release: prepare <version>`.
5. Run `pnpm release:check check <version>` again. Every line but the branch must still pass.
6. Propose the pull request with the `pull-request` skill. Its yes covers the push. Merging needs its own yes.

## 4. Tag, and Build

After the merge, run `git switch main && git pull --ff-only`, then `pnpm release:version check v<version>`. Ask once, then on Ken's yes:

```bash
git tag v<version>
```

```bash
git push origin v<version>
```

The push starts Build. Find its run with `gh run list --workflow build.yml --limit 1`, and watch it in the background with `gh run watch <id> --exit-status`. Report the result and the artifact name.

## 5. Sign and stage

When Build has passed, ask once, then on Ken's yes:

```bash
gh workflow run release.yml -f tag=v<version>
```

Watch its run the same way. Report the draft's address from `gh release view v<version> --json url`, and ask Ken to try both installers.

## 6. Publish

When Ken says the installers work, ask once, then on his yes:

```bash
gh workflow run publish.yml -f tag=v<version>
```

Watch its run. Report the published address, and whether it is a pre-release or the latest release.

## After

- Add a line to the release area's History in `build-order.md` when the version is the first of its kind, such as the first stable release.
- An issue that took real debugging goes in `troubleshooting.md`.
