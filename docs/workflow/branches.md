# Branches

How work reaches `main`: on a named branch, through a pull request, squashed into one commit. Releases are in [releasing.md](releasing.md).

## Rules

- **No direct commits.** Nothing is committed or pushed to `main` or a `release/X.Y` line. A typo fix goes through a branch too.
- **One branch per chunk or task.** A build chunk gets its branch at chunk start, and its pull request at chunk end. Other work, such as a docs change, gets its own.
- **Squash merge.** A pull request lands as one commit on `main`. Its title and body become that commit's subject and body, so they follow the `pull-request` skill.
- **Delete on merge.** The branch goes from GitHub and from this computer when its pull request merges.
- **Checks stay local.** `pnpm check --all` passes before a pull request is proposed. GitHub runs no check on it.

## Names

A branch is `<area>/<slug>`, such as `uplink/chunk-21-scan`, `app/app-37-handover`, or `workflow/branch-rules`.

- **Area.** The part the work changes most, from the `commit` skill: `app`, `release`, `design`, `testdata`, `workflow`, or a plugin id such as `uplink`. A plugin with only docs in `docs/plugins/` counts, so its Steps 1 to 3 have their own area.
- **Slug.** Lowercase words joined by hyphens, 40 characters or fewer. It starts with the ID when there is one: `chunk-21`, `app-37`, `sec-043`.
- **Release lines.** `release/X.Y`, such as `release/0.2`, is a release line, not work. Release tooling work uses any other slug, such as `release/feed-notes`.
- **Worktrees.** A branch an app or tool named for itself, such as `claude/…`, is renamed before its first push: `git branch -m <area>/<slug>`.

## The flow

1. **Start.** From an up-to-date `main`: `git switch main && git pull --ff-only && git switch -c <area>/<slug>`.
2. **Commit** on the branch, following the `commit` skill.
3. **Propose the pull request** with the `pull-request` skill, once `pnpm check --all` passes. One yes covers the push and opening it.
4. **Merge** on the owner's own yes in chat, a second one after the yes to open. The steps are in the `pull-request` skill. They run from the main checkout, because `gh` cannot delete a branch checked out in a worktree.

A branch that needs work from another unmerged branch starts from that branch. After the first one merges, move it onto `main` with `git rebase --onto main <first branch>`, because the squash left the first branch's commits behind.

## What holds the rules

The repo is private on GitHub's free plan, which cannot protect a branch. So the rules are held on this computer.

- **Hooks.** `tools/git/hooks/pre-commit` refuses a commit on `main` or a release line. `tools/git/hooks/pre-push` refuses a push to either, and a branch whose name breaks the rules. Tags push as usual.
- **Turning them on.** Each clone runs `git config core.hooksPath tools/git/hooks` once. `pnpm check:tools` says when it is not set.
- **Agents.** `AGENTS.md` and the `commit` skill hold the same rule, since `--no-verify` skips a hook.
