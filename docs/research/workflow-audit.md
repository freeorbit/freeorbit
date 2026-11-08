# Workflow audit

An audit of every workflow instruction before it moves into the kit: what to keep, merge, cut, reword, or add, for a solo developer and for a team. Written 2026-11-08 from three read-only passes, for Ken's verdicts. The plan it feeds is [workflow-kit.md](workflow-kit.md).

## How it was done

Three read-only passes ran at once, and their findings were merged into themes below. Raw finding IDs keep their pass letter.

| Pass | Read | Raw findings |
| --- | --- | --- |
| A. Rules and docs | AGENTS.md, `docs/workflow/`, the docs index, frames.md, the efficiency log by grep, git churn per doc | 45 |
| B. Skills and agents | Every SKILL.md, agent, and OpenCode command, against Anthropic's skill-authoring practice; use counts from 205 session transcripts | 40 |
| C. Standard practice | Anthropic, OpenCode, GitHub, and agents.md docs, checked against what the repo has | 35 |

Three claims were checked by hand: the dates after today (A-13), the yes-count conflict (A-41), and the two merge procedures (B-17). All three hold.

## Overall

The workflow is sound and mostly within published limits. Its main problems are copies, one person's name, and project detail mixed into generic rules.

- **Within limits.** AGENTS.md is 73 lines, the largest SKILL.md is 217 lines, and every description is under 1,024 characters (C-35).
- **Beyond common practice.** The Always on test, the verify pass on another model, blind data and test agents, synthetic-only data, and SHA-pinned Actions all go past the sources (C, list 2).
- **Copies.** The same rule sits in two to seven places. Copies drift, and three of them already contradict each other.
- **Use.** `code-reviewer` ran 113 times and `commit` 54. `e2e-test` shows none in Claude Code transcripts, with 3 runs in its log, and `make-test-files` none under its current name.

## Themes

Each theme has one recommended action and the chunk it lands in. Ken's verdict goes in the last column.

| ID | Theme | Recommended action | Raw findings | Chunk | Verdict |
| --- | --- | --- | --- | --- | --- |
| W-01 | **Conflicts.** Three rule pairs disagree: how many yeses a PR needs, the merge steps, and how fixtures are written. Two more are unclear: OpenCode's verify model, and reading the efficiency log whole. | Fix now in Freeorbit as a quick change: one yes covers push and opening; merge needs its own; one merge procedure in the skill; fixtures through `make-test-files`. | A-41, B-17, B-07, A-44, A-15, A-38, A-32, A-10 | now | Accepted, done 2026-11-08 |
| W-02 | **Dates after today.** 2026-11-09 was written 105 times on 2026-11-08, in logs, workflow docs, Uplink test data, its Rust stamp, and three story lines. | Fix the dates now, and add a `doc:check` rule that fails a date later than today. | A-13 | now | Accepted 2026-11-08; done for logs and workflow docs only, by Ken's choice, so no story goes stale |
| W-03 | **One home per rule.** Rules are repeated in 2 to 7 places: asking, packages, efficiency, real data, chunk end, test-data refresh and folder table, commit and PR message format, release steps, annotate. | Each rule gets one owning file; the rest link to it. The skill owns the procedure; docs keep the why. | A-01, A-05, A-07, A-09, A-17, A-18, A-22, A-26, A-40, B-04, B-05, B-06, B-09, B-16, B-29, B-33, B-34 | K3 | Accepted 2026-11-08 |
| W-04 | **Roles, not Ken.** 95 mentions in skills and agents, more in docs; one personal identity and email in an always-loaded description; a rule in personal memory that teammates never see. | Name the role from the `decisions` map; read identity from config; move team rules out of memory into the repo. | B-32, B-14, A-12, A-19, A-29, A-37, A-38, A-42, A-06, C-23 | K2 | Accepted 2026-11-08 |
| W-05 | **Generic and project parts mixed.** Tauri, Cargo, GreenMail, window sizes, AI-off, story prefixes, and machine facts sit inside generic steps. | Generic rule in the kit; project principles in the project's constitution; commands in the stack adapter; machine facts cut. | A-03, A-04, A-11, A-23, A-25, A-27, A-28, A-30, A-33, A-34, A-35, A-36, A-39, A-45, B-10, B-13, B-23, B-24, B-31, B-39 | K3 | Accepted 2026-11-08 |
| W-06 | **Prose that should be a script.** About 15 scanner commands retyped each review, a stale chunk lookup in release, a three-command close after each test-data refresh, hand-written OpenCode wrappers. | `scan.sh diff\|full`, `release:check` reads blockers, `testdata refresh-close`, `ai:sync` writes wrappers. Add "a rule that fails twice as text becomes a script or hook" to AGENTS.md. | B-01, B-02, B-28, B-36, B-37, A-08 | K1, K3 | Accepted 2026-11-08 |
| W-07 | **Skill shape.** Long descriptions that hold procedure, two imperative or slogan descriptions, long reference text loaded every run, a persona line, "lives only in this project". | Descriptions say what and when in about 250 characters, in third person; move reference parts to linked files; cut the persona and the project-only line. | B-03, B-11, B-12, B-15, B-21, B-22, B-25, B-26, B-35 | K3 | Accepted 2026-11-08 |
| W-08 | **Blindness rests on prose.** `e2e-tester` has full Bash and `code-reviewer` open web access; blind agents also load AGENTS.md. A crashed hook lets an action through. | Agent-scoped allowlist hooks, a domain allowlist for the reviewer, `omitClaudeMd` for blind agents, hooks that exit 2 and block on failure, a sandbox for Bash agents. | B-19, B-20, C-06, C-20, C-21, C-31 | K4 | Accepted 2026-11-08 |
| W-09 | **Evals for skills.** Nothing tests that a skill still triggers and behaves after a rewrite, and K2 rewrites every description. | One small eval set per skill, run with `claude plugin eval` in the kit's CI, before and after K2. | C-16, C-17, C-18, C-25 | K1 | Accepted 2026-11-08; paused by Ken the same day: one eval exists, none runs automatically |
| W-10 | **Distribution.** K0's absolute paths work on one machine only; cached installs never update without a version bump; a leftover project agent beats the kit's. | Git-source marketplace at project scope; version and tag each plugin; scripts called through `${CLAUDE_PLUGIN_ROOT}`; committed `opencode.json`; doctor fails on same-name project agents. | C-02, C-03, C-08, C-19, C-22, C-24, C-28, B-30 | K1 | Accepted 2026-11-08 |
| W-11 | **Shared settings and secrets.** No committed `.claude/settings.json`; no deny rules for `.env`; secret scanning only at chunk end. | Template settings with plugins, deny rules, and hooks; matching OpenCode permissions; secret scan at commit and in CI. | C-01, C-07, C-09 | K4 | Accepted 2026-11-08 |
| W-12 | **Team gates on GitHub.** No CI on PRs, no branch protection, no CODEOWNERS, templates, or update bot; the author approves their own merge. | Team-mode templates: check workflow, rulesets, CODEOWNERS from roles, PR template with track and `needs` lines, issue templates, Dependabot, approval by another role holder. Solo keeps today's local gates. | C-04, C-05, C-10, C-12, C-13, C-14, C-27, C-29, C-30, A-43 | K4 | Accepted 2026-11-08 |
| W-13 | **Logs at team scale.** `merge=union` may not apply to GitHub's own squash merge; one decisions table conflicts across branches; some lessons live only in the log. | Test union on a real PR in K4, with one file per entry as the fallback; offer ADR files for decisions; copy each held lesson into its owning rule before porting. | C-11, C-15, A-14, A-31 | K4 | Accepted 2026-11-08 |
| W-14 | **Numbers with no reason.** Batch size 5–6 when the tool takes 4, size thresholds, check interval, slug length, and others. | Keep each as a config default with a one-line reason, or cut it. Batch size becomes "up to the tool's limit". | A-02, pass A list 2 | K1 | Accepted 2026-11-08 |
| W-15 | **Small cuts and merges.** A frame-compare section superseded by the screen check, `make-test-files` as a skill, two handoff skills, a hook for `disk-check`. | Cut the old compare section; make `make-test-files` a command; merge handoff into one skill with two modes; disk check as a hook in the stack adapter. | B-08, B-38, B-39, B-40 | K3 | Accepted 2026-11-08 |
| W-16 | **Docs for people.** No CONTRIBUTING or onboarding path; the kit has no LICENSE or SECURITY.md. | `/workflow-init` writes CONTRIBUTING from config; the kit gets LICENSE and SECURITY.md at K1. | C-32, C-33 | K1, K7 | Assumed accepted 2026-11-08, not asked |
| W-17 | **Screen review fills the context.** A deep run reads up to 4 pictures for each of about 126 screens in the main session. | A blind `screen-reader` agent compares pairs and returns differences; the skill keeps the questions. | pass B section 3 | K3 | Accepted 2026-11-08 |
| W-18 | **Keep the enforced set small.** The plan adds four hooks on top of git hooks and script guards. | Each hook names the failure that justified it, from the efficiency log. No hook without one. | C-34, B-27, A-16 | K4 | Assumed accepted 2026-11-08, not asked |

## Keep word for word

The rules the passes judged most valuable, kept as they are in the kit's core, with Ken's names swapped for roles.

- **Never two writers in one checkout.** Held for 14 pull requests since 2026-11-04.
- **The Always on test,** with "or a hook enforces it" added.
- **A visual question comes with its picture,** sent just before, labelled, and saying where to look. The annotate tool moves to the design module.
- **Search before you read; never read a log whole.**
- **Ask at the fork, recommend one option with why, and stop only the dependent work.**
- **One real call before building on an outside service.**
- **Say what a guard or tool protects and costs before building it.**
- **A step that reads what another may still change waits for it.**
- **One entry per row, bullet, or section; scripts match a heading as a whole line.** Union merge depends on it.
- **The agent writes the test-data spec, seeded code writes the data, and the spec author never reads code.**

## What changes in the plan

How the verdicts would change [workflow-kit.md](workflow-kit.md), once accepted.

- **Before K1:** W-01 and W-02 as one quick change in Freeorbit, since they cost little and fix wrong behavior today.
- **K1** gains evals (W-09), a git-source marketplace with versions (W-10), config defaults with reasons (W-14), and LICENSE and SECURITY.md (W-16).
- **K3** moves each rule to one home (W-03), splits generic from project (W-05), and reshapes skills (W-07, W-15, W-17).
- **K4** gains enforced blindness (W-08), shared settings (W-11), team gates (W-12), the union test (W-13), and the hook rule (W-18).

## Raw findings

One line per raw finding, by pass. The full reports are in this session's transcript; the line keeps the action, where, and the change.

### A. Rules and docs

| ID | Action | Where | Change |
| --- | --- | --- | --- |
| A-01 | merge | AGENTS.md:3-6, asking.md:7-27 | Summary stays in AGENTS; asking.md keeps only the 11 decision kinds. |
| A-02 | reword | AGENTS.md:7 | Batch up to the tool's limit, about 5 without one. |
| A-03 | split | AGENTS.md:8-15 | Generic picture rule in core; annotate and pane in design. |
| A-04 | move | AGENTS.md:15 | Browser-pane step to the design skill, optional. |
| A-05 | merge | AGENTS.md:17, asking.md:26, tools.md:34-49 | One copy in AGENTS; tools.md keeps the lists. |
| A-06 | split | tools.md:36,43; testing-by-hand.md:66 | Package manager per person in config. |
| A-07 | merge | AGENTS.md:27-28, efficiency.md:7-9 | Keep in AGENTS; efficiency.md links. |
| A-08 | merge | AGENTS.md:30, efficiency.md:59 | Add "fails twice as text, becomes a script or hook". |
| A-09 | keep | AGENTS.md:34 | Keep; drop the efficiency.md copy. |
| A-10 | reword | AGENTS.md:33 | Ask before parallel sessions; a skill's own read-only subagents need no ask. |
| A-11 | split | efficiency.md:31-41 | Cost column filled by each stack adapter. |
| A-12 | reword | efficiency.md:7,40 | "The people", per-role attention. |
| A-13 | reword | efficiency.md:59, log rows 37-38 | Fix future dates; `doc:check` fails them. |
| A-14 | move | efficiency-log held rows | Copy each held lesson into its rule before porting. |
| A-15 | reword | AGENTS.md:54, efficiency.md:49 | The efficiency check may read its log whole. |
| A-16 | keep | AGENTS.md:47-51 | Keep; add "or a hook enforces it". |
| A-17 | split | AGENTS.md:60-73, writing-docs.md:82-88 | Template table with config paths. |
| A-18 | merge | AGENTS.md:39, four-steps.md:88, writing-docs.md:88,92 | Keep in four-steps; drop writing-docs copies. |
| A-19 | reword | AGENTS.md:40, four-steps.md:84 | Ask once at chunk start, again only for drift found while building. |
| A-20 | split | four-steps.md:62-66 | Chunk end as a numbered list; detail to screen-review. |
| A-21 | reword | four-steps.md:64,66 | Name deep and light for each review and who picks. |
| A-22 | cut | four-steps.md:64, efficiency.md:39 | The guard and hook hold it; cut the copies. |
| A-23 | keep | four-steps.md:55 | Keep generic; stand-in names to testdata. |
| A-24 | keep | four-steps.md:57 | Keep; route to the decision holder. |
| A-25 | split | four-steps.md:50-56 | Commands from module config. |
| A-26 | merge | four-steps.md:60, test-data-process.md:93 | Keep in test-data-process. |
| A-27 | move | four-steps.md:15, frames.md, design-system.md | Window sizes in project config. |
| A-28 | move | four-steps.md:82 and about 6 more | AI-off to the project's constitution. |
| A-29 | reword | four-steps.md:3,13; frames.md:3,40 | "The project", "the designer reviews". |
| A-30 | split | writing-docs.md:7,38-47,104-119 | ID rules generic; prefixes and folders from config. |
| A-31 | keep | writing-docs.md:70-80 | Keep; note union merge relies on it. |
| A-32 | reword | development.md:26-35 | `pnpm check` while working, `--all` before a PR. |
| A-33 | cut | development.md:47 | Cut the machine fact. |
| A-34 | move | development.md, testing-by-hand.md, releasing.md:79-121 | Stay in Freeorbit or the adapter. |
| A-35 | reword | test-data-process.md:3,81; testing-by-hand.md:21 | "Uplink"; decided keychain naming. |
| A-36 | split | test-data-process.md:7-144 | Idea and guardrails generic; CLI to the adapter. |
| A-37 | reword | test-data-process.md:29-84 | The data owner role runs real-data checks. |
| A-38 | reword | code-standards.md:9-13,56,61 | A rule comes from a STD- finding or a dated owner decision. |
| A-39 | split | code-standards.md:25-94 | Generic CS- in the kit; SEC- from the threat model; stack rules from the adapter. |
| A-40 | merge | 7 copies of the real-data rule | AGENTS line and SEC-DATA; the rest link. |
| A-41 | reword | AGENTS.md:45, branches.md:26 | One yes covers push and opening; merge needs its own. |
| A-42 | split | commit skill, memory | Identity from config. |
| A-43 | split | branches.md:11,31-37 | Solo variant; team mode adds CI and protection. |
| A-44 | reword | ai-tools.md:46, review skill:121 | One statement in the skill. |
| A-45 | move | ai-tools.md:16-27 | Adapter internals to the kit's adapter README. |

### B. Skills and agents

| ID | Action | Where | Change |
| --- | --- | --- | --- |
| B-01 | script | code-review-ledger:65-112 | `scan.sh diff\|full`. |
| B-02 | split | code-review-ledger:175-194 | Ledger format to a reference file. |
| B-03 | reword | code-review-ledger description | About 250 characters, what and when. |
| B-04 | cut | four-steps.md:64-66 | Order and two skill names only. |
| B-05 | cut | four-steps.md:53, test-data-process.md:93 | One source, the skill. |
| B-06 | merge | three folder tables | Keep in test-data-process.md. |
| B-07 | reword | make-test-files:13 vs design-test-data:121 | Fixtures through make-test-files. |
| B-08 | cut | app-testing section 4 | Point to screen-review. |
| B-09 | merge | design-frames:74-78 | Keep the Reach-row rule; point to screen-review. |
| B-10 | move | app-testing:39 | Parallel display detail to screen-review. |
| B-11 | split | app-testing:82-107 | `references/stand-ins.md`. |
| B-12 | reword | app-testing:16 | Drop the persona. |
| B-13 | move | app-testing | To stack-tauri-rust; others call commands from config. |
| B-14 | move | commit description | Identity from config. |
| B-15 | cut | commit, pull-request, release | Delete "lives only in this project". |
| B-16 | merge | commit and pull-request | One `message-format.md`. |
| B-17 | reword | pull-request:67-72 vs branches.md:27 | One merge procedure in the skill. |
| B-18 | cut | commit:28-33 | One line once the hook is on. |
| B-19 | reword | code-reviewer:14,39 | Domain allowlist hook, or drop WebSearch. |
| B-20 | reword | e2e-tester:12,27-37 | Agent-scoped Bash allowlist hook. |
| B-21 | reword | e2e-tester:24 | Link a named `tester-commands.md`, not "section 2". |
| B-22 | split | test-data-designer:76-176 | Templates in files. |
| B-23 | move | test-data-designer:47 | Format specs from each plugin's `formats.md`. |
| B-24 | move | design-frames:42-50 | Shell attributes to frames.md. |
| B-25 | reword | design-frames description | Third person, what and when. |
| B-26 | reword | screen-review description | Lead with what it compares. |
| B-27 | keep | screen-review:94 | The script guard; becomes the hook. |
| B-28 | script | release:37 | `release:check` reads blockers. |
| B-29 | cut | release:41-98 | Gates and notes only; link the runbook. |
| B-30 | move | e2e-test:106, release:60 | `ledger.py` to core, or a declared dependency. |
| B-31 | move | code-review-ledger:116-121, e2e-test:82 | Model names in config. |
| B-32 | reword | 95 mentions of Ken | Role from the `decisions` map. |
| B-33 | cut | design-frames:70,78; screen-review:104 | Keep only the box kind. |
| B-34 | cut | app-testing:127, release:103, design-test-data:144 | Always-on repeats; delete. |
| B-35 | reword | design-test-data description | About 250 characters. |
| B-36 | script | design-test-data:59-75 | `testdata refresh-close`. |
| B-37 | script | `.opencode/commands` | `ai:sync` writes a wrapper per manual skill. |
| B-38 | keep | handoff, handoff-resume | Keep; optionally one skill, two modes. |
| B-39 | move | disk-check | Stack adapter, plus a hook. |
| B-40 | cut | make-test-files | A command alias, or fold into design-test-data. |

### C. Standard practice

| ID | Kind | Practice | Source |
| --- | --- | --- | --- |
| C-01 | add | Committed `.claude/settings.json` | [settings](https://code.claude.com/docs/en/settings) |
| C-02 | change | Git-source marketplace at project scope | [host a marketplace](https://code.claude.com/docs/en/plugins/host-marketplace) |
| C-03 | add | Version and pin plugins | [host a marketplace](https://code.claude.com/docs/en/plugins/host-marketplace) |
| C-04 | change | Checks in CI on every PR | [best practices](https://code.claude.com/docs/en/best-practices) |
| C-05 | add | Branch protection or rulesets | [rulesets](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-rulesets/about-rulesets) |
| C-06 | add | Hooks exit 2 and block on failure | [hooks](https://code.claude.com/docs/en/hooks) |
| C-07 | add | Deny rules for `.env` | [permissions](https://code.claude.com/docs/en/permissions) |
| C-08 | add | Committed `opencode.json` | [OpenCode config](https://opencode.ai/docs/config/) |
| C-09 | add | Secret scan at commit and in CI | [gitleaks](https://raw.githubusercontent.com/gitleaks/gitleaks/master/README.md) |
| C-10 | add | CODEOWNERS from roles | [code owners](https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/customizing-your-repository/about-code-owners) |
| C-11 | change | Test `merge=union` on GitHub's squash merge | unverified |
| C-12 | add | PR template with track and sign-offs | GitHub templates, unverified |
| C-13 | add | Issue templates | [GitHub Actions](https://code.claude.com/docs/en/github-actions) |
| C-14 | add | Definition of Ready and Done per track | Scrum guide, unverified |
| C-15 | change | ADR files for decisions | [adr.github.io](https://adr.github.io/) |
| C-16 | add | Skill trigger and output evals | [skills](https://code.claude.com/docs/en/skills), [best practices](https://platform.claude.com/docs/en/agents-and-tools/agent-skills/best-practices) |
| C-17 | add | Test skills on every model used | [best practices](https://platform.claude.com/docs/en/agents-and-tools/agent-skills/best-practices) |
| C-18 | add | `claude plugin validate` in kit CI | [marketplaces](https://code.claude.com/docs/en/plugin-marketplaces) |
| C-19 | add | A project agent beats a plugin agent of the same name | [subagents](https://code.claude.com/docs/en/sub-agents) |
| C-20 | add | Plugin agents ignore hooks and permission frontmatter | [subagents](https://code.claude.com/docs/en/sub-agents) |
| C-21 | change | `omitClaudeMd` for blind agents | [subagents](https://code.claude.com/docs/en/sub-agents) |
| C-22 | change | Scripts through `${CLAUDE_PLUGIN_ROOT}` | [hooks](https://code.claude.com/docs/en/hooks) |
| C-23 | add | Team rules in the repo, not auto memory | [memory](https://code.claude.com/docs/en/memory) |
| C-24 | add | Keep the `@AGENTS.md` import | [memory](https://code.claude.com/docs/en/memory) |
| C-25 | add | Audit instructions for contradictions | [memory](https://code.claude.com/docs/en/memory) |
| C-26 | add | Nested AGENTS.md for stack and area rules | [memory](https://code.claude.com/docs/en/memory) |
| C-27 | add | Dependency update bot | [Dependabot](https://docs.github.com/en/code-security/dependabot/dependabot-version-updates/about-dependabot-version-updates) |
| C-28 | add | `.worktreeinclude` and worktree setup | [best practices](https://code.claude.com/docs/en/best-practices) |
| C-29 | add | Optional agent review in CI | [GitHub Actions](https://code.claude.com/docs/en/github-actions) |
| C-30 | add | Approval by someone other than the author | [GitHub Actions](https://code.claude.com/docs/en/github-actions) |
| C-31 | add | Sandbox for Bash agents | [permissions](https://code.claude.com/docs/en/permissions) |
| C-32 | add | CONTRIBUTING and onboarding | GitHub guidelines, unverified |
| C-33 | add | LICENSE and SECURITY.md for the kit | GitHub security policy, unverified |
| C-34 | change | Keep the enforced set small | [best practices](https://code.claude.com/docs/en/best-practices) |
| C-35 | have | Short instructions and skills within limits | [best practices](https://platform.claude.com/docs/en/agents-and-tools/agent-skills/best-practices) |
