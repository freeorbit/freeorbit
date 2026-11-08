---
name: code-review-ledger
description: >-
  Runs Freeorbit's read-only code review and keeps its findings ledger. Runs
  the dependency scanners, then the code-reviewer agent in security and
  structure modes, then a verify pass on another model, merges the delta into
  docs/log/review-findings.md, and asks Ken for a verdict on each new or changed
  finding. Diff mode reviews everything changed since the last reviewed
  commit, including any backlog Ken deferred; full mode reviews everything. At
  chunk end it asks Ken to run now or defer. Use at chunk end before the commit
  proposal, and when Ken asks for a review, a security check, a CVE or
  dependency check, or an architecture or structure review.
---

# Code review ledger

The rubric is `docs/workflow/code-standards.md`. The ledger is `docs/log/review-findings.md`, and closed findings keep their details in `docs/log/review-findings-closed.md`. The agent is `code-reviewer`. It is read-only. Only this skill writes either file.

The ledger's header keeps three lines of state, and a `Light runs` table under them:

```text
Last reviewed: <short commit> on <date>, <diff | full>[, plus uncommitted changes].
Deep reviewed: <short commit> on <date>.
Deferred: none. | Deferred: <n> times, last at <short HEAD> on <date>.
```

`Last reviewed` moves when any review runs. A deferral never moves it, so the backlog is always `Last reviewed..HEAD` plus uncommitted changes.

A run is **deep** or **light**. Step 3 has the models for each. `Deep reviewed` moves only on a deep run, so the code a deep pass has not seen is always `Deep reviewed..HEAD` plus uncommitted changes. Each light run adds a row to `Light runs`:

```text
| <range> | <date> | <diff or full> |
```

## 0. Trigger

- **Manual**: Ken asks for a review. There is no defer prompt. Ask once with the structured question tool whether to run deep or light, unless he named one. A full review runs as below. A diff review covers the whole backlog since `Last reviewed`, deferred chunks included.
- **Automatic**: chunk end, before the commit proposal. Ask Ken once with the structured question tool: run a light diff review now, run a deep one now, or defer it.
  - **Show** the range (`<Last reviewed>..HEAD`, plus uncommitted when there is any), the commit count from `git rev-list --count <Last reviewed>..HEAD`, and the `Deferred` line when it is not `none`.
  - **Light runs waiting:** when `Light runs` has rows, also show the range a deep run would cover, `<Deep reviewed>..HEAD`, and its commit count.
  - **Recommend** light, or deep when two or more light runs are waiting.
  - **Run now**: go on to step 1 in diff mode, as the run he picked.
  - **Defer**: run nothing, scans included. Run `ledger.py defer --at <short HEAD>`, which adds one to the count, or starts at 1, with the date. It leaves `Last reviewed` alone.
  - **After a defer**, tell Ken the backlog will be reviewed the next time he runs it, then go on to the commit proposal. The ledger edit is committed with the chunk.

## 1. Scope

Read the state at the top of the ledger. A light run starts from `Last reviewed`. A deep run starts from `Deep reviewed`, so it covers every light run in one go. That commit is `<commit>` below.

- **Diff mode**, the default at chunk end: the files from `git diff --name-only <commit>..HEAD`, plus uncommitted changes from `git status --porcelain`. With a backlog, this one range already covers every deferred chunk; do not review them one at a time. Leave out `docs/`, generated `bindings.ts`, and fixture bytes under `tools/testdata/fixtures/`.
- **Full mode**, when Ken asks, or when `Last reviewed` is `none`: every tracked code file.

If diff mode has no code files and no lockfile changed, run only the every-run scans in step 2. If they have nothing new either, say "No new findings" and stop.

## 2. Scan

Run the scanners yourself. The agent has no shell and no network for this.

- **Output** goes to `.cache/review-scan/`. It is gitignored and inside the repo, because the agent in OpenCode cannot read outside it.
- **Start empty**, so an old result is not read as new.
- **Exit codes.** A non-zero exit means "found something", not "failed". Read the stderr file before treating a run as failed.

If any scanner is missing, `pnpm check:tools` names it. Stop and give the install command from `docs/workflow/tools.md`. Do not install it.

Every run, about 15 seconds in all:

```bash
SCAN=.cache/review-scan
rm -rf $SCAN && mkdir -p $SCAN
cargo audit --json > $SCAN/cargo-audit.json 2> $SCAN/cargo-audit.err
cargo deny check advisories > $SCAN/deny-advisories.txt 2>&1
osv-scanner scan source -L Cargo.lock -L pnpm-lock.yaml -L fuzz/Cargo.lock --format json > $SCAN/osv.json 2> $SCAN/osv.err
pnpm audit --json > $SCAN/pnpm-audit.json 2> $SCAN/pnpm-audit.err
gitleaks detect --source . --redact --no-banner --report-format json --report-path $SCAN/gitleaks.json > $SCAN/gitleaks.err 2>&1
```

New advisories are published against versions already in the lockfile, so these run even when nothing changed.

Full mode, or when `Cargo.lock`, `pnpm-lock.yaml`, a `Cargo.toml`, or a `package.json` changed since `Last reviewed`. The outdated check takes about 25 seconds, one crates.io lookup per direct dependency. `cargo outdated` is not used: it reports every dependency up to date here (see troubleshooting.md).

```bash
cargo metadata --format-version 1 --locked | python3 -I .claude/skills/code-review-ledger/scripts/direct-outdated.py $SCAN
pnpm outdated -r --format json > $SCAN/pnpm-outdated.json 2> $SCAN/pnpm-outdated.err
cargo machete > $SCAN/machete.txt 2>&1
cargo deny check bans licenses sources > $SCAN/deny-policy.txt 2>&1
```

Full mode only, about 2 minutes, with no model. A crash leaves its input under `fuzz/artifacts/` and a non-zero exit:

```bash
pnpm --silent fuzz mbox -- -max_total_time=60 > $SCAN/fuzz-mbox.txt 2>&1
pnpm --silent fuzz archive -- -max_total_time=60 > $SCAN/fuzz-archive.txt 2>&1
```

`cargo deny check bans licenses sources` needs a `deny.toml` at the root. If there is none:

1. Draft a minimal one: the licenses the lockfile already uses, crates.io as the only source, and `allow-wildcard-paths` for our own path dependencies.
2. Test it with `cargo deny --config <draft> check bans licenses sources`. `--config` goes before `check`.
3. Show it to Ken, and skip that check until he agrees.

Every run with code in scope, in under a second, with no new dependency. Pass the step 1 list in diff mode, and leave it out in full mode. `cargo machete` always runs here, because structure mode owns unused dependencies:

```bash
python3 -I .claude/skills/code-review-ledger/scripts/structure-scan.py $SCAN [<file holding the step 1 list>]
cargo machete > $SCAN/machete.txt 2>&1
```

A light diff run, when there are code changes, also writes the changes the agent starts from. A deep run does not, so it reads whole files. The pathspecs are the step 1 leave-outs, plus the lockfiles, which the scanners cover:

```bash
git diff <commit> -- . ':!docs' ':!*bindings.ts' ':!tools/testdata/fixtures' ':!Cargo.lock' ':!pnpm-lock.yaml' > $SCAN/changes.diff
```

## 3. Review

| Run | Security and structure | Verify |
| --- | --- | --- |
| Deep | `opus` | `sonnet` |
| Light | `sonnet` | `opus` |

In Claude Code, pass that `model` to each subagent. In OpenCode, run security and structure on the session model, and verify on an available fully qualified `provider/model` different from it. If none is available, ask Ken rather than verifying with the same model. Record an OpenCode run as light.

Run the `code-reviewer` agent twice, and the two runs may go in parallel. The prompt holds only these lines. Name each scanner file, because search tools can skip a gitignored folder. Do not add your own view of the code, this chat's reasoning, or what you expect it to find:

```text
Mode: security
Scope: full | <file list>
Diff: .cache/review-scan/changes.diff
Scanner output: .cache/review-scan, files: <file names>
Ledger: docs/log/review-findings.md
```

```text
Mode: structure
Scope: full | <file list>
Diff: .cache/review-scan/changes.diff
Scanner output: .cache/review-scan, files: structure.txt, machete.txt
Ledger: docs/log/review-findings.md
```

Leave out the `Diff` line if no diff file was written.

## 4. Verify

Merge the "New" and "Changed" sections of both deltas into one list of drafts. Run `code-reviewer` once more so a different model checks the work.

- **Claude Code:** use the verify model from step 3.
- **OpenCode:** look up an available fully qualified `provider/model` different from the session model, and pass it as the subagent model. Do not guess the ID.
- **No different model:** ask Ken instead of silently using the same model.

```text
Mode: verify
Drafts:
<the merged drafts, as the agent wrote them>
```

Drop what it drops. Apply its downgrades. Keep a dropped draft's ID and reason for the summary to Ken, but do not write it into the ledger.

## 5. Apply

Change the ledger with `ledger.py`, never by hand or with a script of your own. It keeps a finding's rows in step, moves it between groups and files, and refuses a change that leaves the ledger out of step. Do not read the closed file in full.

```bash
L="python3 -I .claude/skills/code-review-ledger/scripts/ledger.py"
$L add .cache/review-scan/findings.json      # prints each new ID
$L set MOD-031 --status fixed --note "Fixed in abc1234."
$L set SEC-020 --status accepted --decision "Accept, fix now, 2026-11-02."
$L state --last "abc on 2026-11-02, diff." --deep "abc on 2026-11-02."
$L state --last "abc on 2026-11-02, diff." --light "| \`a..b\` | 2026-11-02 | diff |"
$L defer --at abc1234
$L summary
$L check
```

`add` reads a JSON list of objects with `prefix`, `title`, `severity`, `confidence`, `rule`, `where`, `evidence`, `why`, `suggestion`, and optionally `note` and `found`. What it keeps, for reading the ledger:

- **Three groups**, by what is left to do. **Open**: proposed, accepted, deferred. **Fixed, waiting for review**: fixed. **Closed**: verified, rejected, accepted-risk, superseded. An empty group says "None." and is kept.
- **Summary** has one table per group, one row per finding, Open and Fixed in the ledger and Closed in the closed file: `| [ID](#id) | Severity | Status | Title | Where |`. Where is the main file and line, or the advisory ID, as a short code span.
- **The detail sections** use the Open and Fixed, waiting for review headings here, and Closed details are in the closed file.
  - Each finding is `### <ID>`, its title in bold, and a two-column `| Field | Value |` table.
  - The rows are Status, Severity, Confidence, Rule, Note (only when there is one, such as a conflict with a decision), Found, Evidence, Why it matters, Suggestion, Decision.
  - Escape `|` in a cell as `\|`.
- **The closed file** holds the Closed summary table under `## Summary` and the detail sections under `## Details`, both newest first, so the ledger stays the size of what is left to do.
  - A finding's row and details move there in the step that closes it, and back to the ledger, under Open, when it comes back.
  - Every row links `#id`, in its own file.

Keep the summary row and the detail table in step on every change. When a finding moves between groups, move both.

- A new finding gets the next free number for its prefix, Status `proposed`, Found `<date> at <short commit>`, and goes under Open.
- "Changed" edits that finding's Evidence or Severity cell and adds the date and what changed to the Note row.
- A finding fixed in a chunk becomes `fixed`, moves to Fixed, waiting for review, and its Note row names the commit that holds the fix.
- "Now fixed" moves a `fixed` finding to `verified` under Closed. A finding still `proposed` or `accepted` that is gone becomes `fixed` with the evidence in its Note row, moves to Fixed, waiting for review, and is shown to Ken.
- A `fixed` finding the agent found still there goes back to `accepted` under Open, with a dated Note.
- Leave "Still present" findings as they are.

## 6. Ask Ken

Ask once, with the structured question tool, in batches of about 5, or the tool's limit if that is fewer.

- **One question per new or changed finding:** the ID, severity, title, and evidence in a line.
- **Options:** Accept, Defer, and Reject, plus Accept risk for a `SEC-` or `DEP-` finding. Ken can add a note with "Other".
- **Recommend** one and say why.

Write each answer into the finding's Status cell (in both tables) and its Decision row as `<note>, <date>`. Move a rejected, accepted-risk, or superseded finding under Closed. A deferred one stays under Open.

An accepted `STD-` finding adds its rule to `docs/workflow/code-standards.md`, with the date, and the finding moves to Closed as `verified`.

Accepted findings are work. Fix the small ones in this chunk if Ken agrees. A larger one is proposed as a session of its own.

## 7. Close

Set `Last reviewed: <short HEAD> on <date>, <diff | full>`. When there were uncommitted changes, add "plus uncommitted changes". Set `Deferred: none.`, since a diff or full run covers the backlog. This applies to the "No new findings" stop in step 1 too.

- **Light run**: add its row to `Light runs`, with the range it covered, such as `be1c00e..7bd3268`, plus "and uncommitted" when there were any. Remove the table's "None." line.
- **Deep run**: set `Deep reviewed: <short HEAD> on <date>.` and clear `Light runs` back to "None.". A full deep run does the same.

The ledger is committed with the chunk.
