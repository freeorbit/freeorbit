---
name: commit
description: >-
  Commits Dealphabet changes. When Ken asks to commit and the git identity is
  ordinarylinuxuser <kentparker666@gmail.com>, commits without asking. When the
  agent wants to commit on its own, or the identity differs, proposes the
  commit and waits for Ken's yes. A commit may hold more than one topic. The
  message names each topic, and the description explains each one. In chat,
  shows only the message. Do not list the files. Use when Ken mentions a
  commit, committing, or a commit message, and whenever the agent is about to
  commit.
---

# Commit

This skill lives only in this project. It overrides "Ask before commit or push" in ~/.claude/CLAUDE.md for commits in this repo only. Pushes and pull requests still follow that file.

## When to ask

Read the identity with `git config user.name` and `git config user.email`.

- **Ken asked.** He ran this skill, or said in chat to commit. If the identity is `ordinarylinuxuser` and `kentparker666@gmail.com`, commit without asking. His request is the yes. If either differs, show both and ask once before committing.
- **The agent wants to commit.** Ken did not ask in this turn: a chunk end, a plan step, a task that mentions committing, or a commit you think is due. Propose it and wait. Do not run `git commit` until Ken agrees in a later message, and do not ask again after he agrees. A plan or a todo is not a yes. His reply to the proposal is.

## Read the diff

Run `git status`, `git diff` (staged and unstaged), and `git log -5 --oneline` for recent messages. Judge from the diff, not from the task description.

## Topics

A topic is one reason. The change and the docs or tests that exist for that reason are part of that topic.

A commit may hold more than one topic. Do not stop, and do not ask Ken to split it. Name every topic in the message, then explain each one in the description, in the same order. Do not leave a topic out of either.

## The message

No type prefix (`feat`, `fix`, `docs`). No list of files.

One topic: one or two sentences on why.

More than one topic: one or two sentences that name every topic. The description then gives each topic its own one or two sentences on why.

Good, one topic: `Record the agreed dashboard direction so the frames can be redrawn against it.`

Good, mixed:

```
Show the app on the desktop GPU, read frames from open Lunacy, and install a plugin only after its permissions are reviewed.

The test window opens on the desktop display so a run can be watched. A hidden display is only for when that is asked.

Review copies stand in for Lunacy only while they still match the saved design, so a stale export is not treated as the frame.

A plugin installs after each required line is accepted, and a declined optional AI tool is recorded without blocking the install.
```

Bad: `docs: update direction.md, screens.md, and approach.md`

The commit itself always carries the whole message and description.

## What to show in chat

Show only the message. Do not show the description, the files, the paths, or a count of them.

- **Proposal** (the agent wants to commit): the branch and the message, then ask once and wait. Add the author and email only when they are not the expected identity above.
- **After committing**: the short hash and the message.
