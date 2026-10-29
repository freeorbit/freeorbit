---
name: code-review-ledger
description: >-
  Runs Dealphabet's read-only code review and keeps its findings ledger. Runs
  the dependency scanners, then the code-reviewer agent in security and
  structure modes, then a verify pass on another model, merges the delta into
  docs/reviews/findings.md, and asks Ken for a verdict on each new or changed
  finding. Diff mode reviews what changed since the last reviewed commit; full
  mode reviews everything. Use at chunk end before the commit proposal, and
  when Ken asks for a review, a security check, a CVE or dependency check, or
  an architecture or structure review.
---

# Code review ledger

The rubric is `docs/process/code-standards.md`. The ledger is `docs/reviews/findings.md`. The agent is `code-reviewer`. It is read-only. Only this skill writes the ledger.

## 1. Scope

Read `Last reviewed:` at the top of the ledger.

- **Diff mode**, the default at chunk end: the files from `git diff --name-only <commit>..HEAD`, plus uncommitted changes from `git status --porcelain`. Leave out `docs/`, generated `bindings.ts`, and fixture bytes under `tools/testdata/fixtures/`.
- **Full mode**, when Ken asks, or when `Last reviewed` is `none`: every tracked code file.

If diff mode has no code files and no lockfile changed, run only the every-run scans in step 2. If they have nothing new either, say "No new findings" and stop.

## 2. Scan

Run the scanners yourself. The agent has no shell and no network for this. Write the output to a `scan/` folder in the scratchpad. A non-zero exit means "found something", not "failed". Read the stderr file before treating a run as failed.

If any scanner is missing, stop and give Ken the install command. Do not install it:

```bash
sudo pacman -S cargo-audit cargo-deny osv-scanner cargo-machete
```

Every run, about 15 seconds in all:

```bash
cargo audit --json > $SCAN/cargo-audit.json 2> $SCAN/cargo-audit.err
cargo deny check advisories > $SCAN/deny-advisories.txt 2>&1
osv-scanner scan source -L Cargo.lock -L pnpm-lock.yaml --format json > $SCAN/osv.json 2> $SCAN/osv.err
pnpm audit --json > $SCAN/pnpm-audit.json 2> $SCAN/pnpm-audit.err
```

New advisories are published against versions already in the lockfile, so these run even when nothing changed.

Full mode, or when `Cargo.lock`, `pnpm-lock.yaml`, a `Cargo.toml`, or a `package.json` changed since `Last reviewed`. The outdated check takes about 25 seconds, one crates.io lookup per direct dependency. `cargo outdated` is not used: it reports every dependency up to date here (see troubleshooting.md).

```bash
cargo metadata --format-version 1 --locked | python3 -I .claude/skills/code-review-ledger/direct-outdated.py $SCAN
pnpm outdated -r --format json > $SCAN/pnpm-outdated.json 2> $SCAN/pnpm-outdated.err
cargo machete > $SCAN/machete.txt 2>&1
cargo deny check bans licenses sources > $SCAN/deny-policy.txt 2>&1
```

`cargo deny check bans licenses sources` needs a `deny.toml` at the root. If there is none, draft a minimal one (the licenses the lockfile already uses, crates.io as the only source, `allow-wildcard-paths` for our own path dependencies), test it with `cargo deny --config <draft> check bans licenses sources`, show it to Ken, and skip that check until he agrees. Note that `--config` goes before `check`.

## 3. Review

Run the `code-reviewer` agent twice, and the two runs may go in parallel. The prompt holds only these lines. Do not add your own view of the code, this chat's reasoning, or what you expect it to find:

```text
Mode: security
Scope: full | <file list>
Scanner output: <scratchpad>/scan
Ledger: docs/reviews/findings.md
```

```text
Mode: structure
Scope: full | <file list>
Ledger: docs/reviews/findings.md
```

## 4. Verify

Merge the "New" and "Changed" sections of both deltas into one list of drafts. Run `code-reviewer` once more, with `model: sonnet`, so a different model checks the work:

```text
Mode: verify
Drafts:
<the merged drafts, as the agent wrote them>
```

Drop what it drops. Apply its downgrades. Keep a dropped draft's ID and reason for the summary to Ken, but do not write it into the ledger.

## 5. Apply

Edit the ledger. Do not rewrite it. Its layout is tables, so Ken can scan it:

- **Summary** has two tables, Open and Closed, one row per finding: `| [ID](#id) | Severity | Status | Title | Where |`. Where is the main file and line, or the advisory ID, as a short code span.
- **Open** and **Closed** hold the details. Each finding is `### <ID>`, its title in bold, and a two-column `| Field | Value |` table with the rows Status, Severity, Confidence, Rule, Note (only when there is one, such as a conflict with a decision), Found, Evidence, Why it matters, Suggestion, Decision. Escape `|` in a cell as `\|`.

Keep the summary row and the detail table in step on every change. When a finding moves between Open and Closed, move both.

- A new finding gets the next free number for its prefix, Status `proposed`, Found `<date> at <short commit>`, and goes under Open.
- "Changed" edits that finding's Evidence or Severity cell and adds the date and what changed to the Note row.
- "Now fixed" moves a `fixed` finding to `verified` under Closed. A finding still `proposed` or `accepted` that is gone becomes `fixed` with the evidence in its Note row, and is shown to Ken.
- A `fixed` finding the agent found still there goes back to `accepted`, with a dated Note.
- Leave "Still present" findings as they are.

## 6. Ask Ken

Ask once, with AskUserQuestion, in batches of about 5. One question per new or changed finding: the ID, severity, title, and evidence in a line. The options are Accept, Defer, and Reject, plus Accept risk for a `SEC-` or `DEP-` finding. Recommend one and say why. Ken can add a note with "Other".

Write each answer into the finding's Status cell (in both tables) and its Decision row as `<note>, <date>`. Move a rejected, accepted-risk, or superseded finding under Closed. A deferred one stays under Open.

An accepted `STD-` finding adds its rule to `docs/process/code-standards.md`, with the date, and the finding moves to Closed as `verified`.

Accepted findings are work. Fix the small ones in this chunk if Ken agrees. A larger one is proposed as a session of its own.

## 7. Close

Set `Last reviewed: <short HEAD> on <date>`. When there were uncommitted changes, add "plus uncommitted changes". The ledger is committed with the chunk.
