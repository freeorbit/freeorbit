---
name: pull-request
description: >-
  Proposes a Freeorbit pull request and waits for Ken's yes before pushing or
  opening it. The title is the area and what changed, in 72 characters or
  fewer. The body gives one short ID-first line per topic. One yes covers the
  pull request and the push it needs. Use when Ken mentions a pull request, a
  PR, or opening a PR.
---

# Pull request

This skill lives only in this project.

Propose the pull request once. This proposal is the only ask. Do not push and do not run `gh pr create` until Ken agrees to it in a later message, and do not ask again after he agrees. That yes covers the push the pull request needs. A plan, a todo, or a task that mentions a pull request is not a yes. His reply to the proposal is.

## Read the branch

Run `git status`, the branch tracking, `git log <base>..HEAD`, and `git diff <base>...HEAD`. Judge from the commits on the branch, not from the task description.

## One pull request

Open one pull request for the branch, ready for review. If the branch has more than one topic, the body lists each. Do not split unless Ken asked to.

## Title and body

They follow the same rules as a commit message, in the `commit` skill: a reader sees the title in a list, and the body says enough to find the why.

**Title.** `area: what changed`, in 72 characters or fewer, with no full stop. The area is the part of the project the branch changes most, from the list in the `commit` skill. No commit type (`feat`, `fix`, `docs`), and no file names. A one-commit branch can use its commit subject.

**Body.** One bullet per topic across the branch's commits, in order of weight, each starting with its ID when it has one (DR-05, SEC-043, chunk 19h). One line on what changed and why, two at most. The full reasons stay in the docs the IDs point to. No test plan unless Ken asked for one.

Good:

```
downlink: name the plugin and write its Step 1

- Stories DR-01 to DR-20 and flows, from the data requests research.
- APP-37 and GM-33: hand services over from Uplink when the user
  approves, so neither plugin reads the other's data.
```

Bad title: `docs: update direction.md, screens.md, and approach.md`

Bad title: the whole reason in a sentence. It is cut off in every list that shows it.

## What to show

- The branch, and the base it would merge into
- The commits, by subject
- The title
- The body
- That this yes also pushes the branch

Then ask once, and wait.
