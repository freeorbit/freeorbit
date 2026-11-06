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
  - The one exception is the notes. Their FAILs are expected here, because step 3 drafts them. Say so, and go on.
- **WARN** goes to Ken, who accepts it or stops.
- **Open questions.** Run `pnpm doc:find "Chunks 19c" docs/log/open-questions.md` and list each item that a release still waits on, such as the update host, a Windows run, or the rename. For a pre-release, Ken accepts each one or stops. For a stable version, each one stops the release until it is resolved.

Then run `pnpm check --all` in the background. A failure stops the release.

## 3. Prepare

Ask once, then on Ken's yes:

1. Start `release/prepare-<version with hyphens>` from `main`, such as `release/prepare-0-2-0-rc-1`.
2. Run `pnpm release:version set <version>`.
3. Draft the notes, as in [Draft the notes](#draft-the-notes), and write them under `## Unreleased` once Ken accepts them.
4. Stable only: rename `## Unreleased` to `## <version> (YYYY-MM-DD)` with today's date, and start a new empty `## Unreleased` above it. A pre-release leaves its notes under Unreleased.
5. Commit with the `commit` skill, as `release: prepare <version>`.
6. Run `pnpm release:check check <version>` again. Every line but the branch must still pass.
7. Propose the pull request with the `pull-request` skill. Its yes covers the push. Merging needs its own yes.

### Draft the notes

The notes cover the whole line since the last stable version. Each pre-release of the line redrafts the same Unreleased section, so the stable version's notes are the line's notes.

1. **Gather.** Find the last stable tag with `git tag --list 'v*' --sort=-v:refname` (one with no `-rc.`). Read `git log --format='%s%n%b' <that tag>..HEAD`, or the whole log when there is none. Keep the text under `## Unreleased` too.
2. **Find what users see.** Each commit body names IDs. Look up each story ID (APP-, GM-, DR-, and the like) with `pnpm doc:find <ID>` in `docs/app/user-stories.md` or the plugin's `docs/plugins/<plugin-id>/user-stories.md`, and write from what the story says the user can do.
   - Leave out work the user never sees: test data, docs, workflow, agent configuration, review findings with no visible effect, and the release tooling.
   - A finding or E2E entry with a visible effect is a fix. Write what went wrong as the user saw it, from its entry in `review-findings.md`, or in `review-findings-closed.md` once it is closed.
3. **Sort** each change under the template's headings in `CHANGELOG.md`. Start an entry with **Uplink:**, **Downlink:**, or another plugin's name when it belongs to one. Data that moves, a setting that resets, or anything that stops working goes under Before you update. An open finding or question users would meet goes under Known issues.
4. **Merge** with what was under Unreleased. Keep Ken's own wording, and add only what it lacks.
5. **Write** the summary last: a sentence or two on what the release is about.
6. **Show** the draft to Ken whole, with the commits each entry came from listed below it. Change it as he says. Write it only on his yes. No internal ID goes into the notes.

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
