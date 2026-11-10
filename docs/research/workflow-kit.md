# Workflow kit

A proposal to turn Freeorbit's agent workflow into a modular kit that a solo developer or a team of 4 to 5 can install in any project and stack. Written 2026-11-08 for Ken's review. Nothing here is decided until it moves to `decisions.md`.

## Decided so far

Ken's answers on 2026-11-08, which the rest of this file builds on.

| Question | Answer |
| --- | --- |
| Packaging | Claude Code plugins, listed in one marketplace. |
| Kit home | A new, separate repo. Freeorbit installs it like any other project. |
| Roles | Owner, Designer, Developer, Reviewer (QA and security). One person can hold any mix; solo holds all. |
| MCP slots | Issue tracker and design tool, each with the markdown or HTML fallback we use today. |
| A decision whose role is absent | Ask whoever drives the session, flag it for sign-off, stop only the work that depends on it. |
| Team logs | Same markdown files, `merge=union`, and the tracker when one is connected. |
| Hooks | Ship guards as Claude Code hooks, each turned on in the project's config. |
| This session | The proposal only. The build waits for Ken's yes. |

## What we compared

What each tried-and-tested workflow does well, and what the kit takes from it.

| Source | What it does | What we take |
| --- | --- | --- |
| Anthropic's Claude Code practice | Explore, plan, code, commit. A short always-loaded file. Hooks for rules that must hold every time. Plugins bundle skills, agents, hooks, and MCP config. | The plugin and marketplace layout, and hooks for rules that failed as text. |
| [GitHub Spec Kit](https://github.com/LinkedInLearning/spec-driven-development-with-github-spec-kit-4641001) | Constitution, specify, clarify, plan, tasks, analyze, implement. | Our four steps already match it. Take the explicit "constitution": the project's always-on rules as one template filled at init. |
| [BMAD method](https://www.mintlify.com/bmad-code-org/BMAD-METHOD/reference/agents/overview) | One agent per role (analyst, PM, architect, dev, QA), and scale tracks from a quick flow to enterprise. | Roles as owners of decisions, not as separate agents. Tracks, so a typo fix does not run a chunk's ceremony. |
| [Nested AGENTS.md](https://dev.to/promptmaster/agentsmd-in-a-monorepo-nested-files-and-precedence-1b7d) | A root file plus one per top-level package, the closest one applies. | Keep the root short. A stack module can add a nested file where a package needs its own rules. |
| [Team plugin guides](https://www.developersdigest.tech/blog/claude-code-plugins-for-teams-2026) | Project-scope plugins committed to the repo, a focused set of 5 to 7, MCP servers in the plugin. | One core plugin and optional modules, so a project turns on only what it uses. |

Most results were third-party guides. The plugin file layout gets checked against the official docs in the first spike, below.

## What the kit keeps

Every key function of today's workflow, and the module it moves to. None is dropped.

| Function today | Module |
| --- | --- |
| Asking rules, visual questions with `design:annotate` sheets | core (asking), design (sheets) |
| Efficiency hypothesis, its log, the check every 5 chunks, script what repeats, parallel work | core |
| Four steps, revisiting a step, early ideas to open questions | steps |
| Chunk start and end, story and frame drift check, build order, Reach gate | steps |
| Synthetic data only, the blind test-data designer, stale and journeys checks | testdata |
| Code standards, review ledger with deep, light, and defer, verify on another model | review |
| Design frames, design system, looks, screen review | design |
| Blind end-to-end tester and its run log | e2e |
| Branch names, git hooks, commit and pull-request skills with a yes each | core |
| Doc format, `doc:check`, `doc:find`, `doc:facts`, the Always on test | core |
| Troubleshooting log, decisions, open questions | core |
| Claude Code and OpenCode parity, handoff and resume | core |
| Release, version, changelog | release |
| App testing, disk check, `pnpm try` | stack adapter, such as `stack-tauri-rust` |
| Never install a system package | core |

## Gaps found

What stops the workflow moving to another project or team today, with the evidence.

- **One person is hard-coded.** "Ken" appears 159 times in AGENTS.md, the workflow docs, skills, and agents.
  - Every ask, verdict, and yes assumes one person holds every role.
- **Generic and project-specific are mixed.** Skills name Tauri, Cargo, Uplink, and Downlink. `doc-facts.mjs` hard-codes six log paths on lines 19 to 24.
  - The scripts read the repo's shape, so most need only a config, not a rewrite.
- **Text rules keep failing between scripts.** The efficiency log holds three repeats, each fixed only once a script refused the wrong step.
  - The screen review started before the code review twice, after a written rule.
- **No team mechanics.** Append-only logs conflict across branches. Checks run only locally, and the free private plan cannot protect a branch.
- **No outside systems.** Questions, findings, and chunks live only in markdown. A team usually has a tracker.
- **One weight for every change.** A docs fix and a chunk both go through the same branch rules, and nothing names a lighter path.

## Kit layout

One repo with a marketplace and one plugin per module. A project installs `core` and the modules it needs.

```text
agent-workflow-kit/
  .claude-plugin/marketplace.json
  plugins/
    core/        asking, efficiency, docs and log scripts, branches, commit, pull-request,
                 handoff, troubleshooting, hooks, workflow-init, workflow-doctor
    steps/       four steps, chunk start and end, build order, drift check
    design/      design-frames, annotate, screen-review, design-system templates
    testdata/    design-test-data, test-data-designer, make-test-files
    review/      code-review-ledger, code-reviewer, code-standards template
    e2e/         e2e-test, e2e-tester
    release/     release skill, version and changelog scripts
    stack-tauri-rust/   app-testing driver, disk-check, check and run commands
  templates/     AGENTS.md, docs skeleton, .gitattributes, config
```

- **A skill runs the step; its agent does the blind part.** A skill is what a person or the main agent calls. An agent is a subagent the skill starts, with a narrow read list so it stays blind to code. Only the skill writes files and asks anyone.
- **Naming rule.** A skill is named for the job, such as `e2e-test`. Its agent is named for the role, such as `e2e-tester`. The pairs today:

| Module | Skill: runs the step | Agent: the blind worker it starts |
| --- | --- | --- |
| testdata | `design-test-data` starts the designer, checks its draft stayed blind, merges accepted rules, and keeps the generator in `tools/testdata` in step. | `test-data-designer` reads only stories, flows, and the test-data folder, and returns a draft spec or a delta. It never sees code. |
| e2e | `e2e-test` picks the journeys, starts the tester, replays each draft finding to confirm it, and writes the ledger and run log. | `e2e-tester` acts as the user on a synthetic scenario and returns draft findings with replay steps. It never sees code. |
| review | `code-review-ledger` runs the scanners and the reviewer, then a verify pass, merges the delta, and asks for verdicts. | `code-reviewer` reads code and scans and returns draft findings. It never edits. |

- **Each plugin** has `.claude-plugin/plugin.json`, `skills/`, `agents/`, `hooks/hooks.json`, `scripts/`, and an optional `.mcp.json`.
- **Project data stays in the project.** Logs, stories, frames, and test data never move into the kit. The kit's scripts find them through the config.
- **Scripts keep Node's standard library only**, as the adapter does today, so the kit adds no dependency to any project.
- **Stack adapters** hold everything that knows a language or framework. A new stack is a new adapter, or the generic one the init writes from answers.

## Project config

One file, `.workflow/config.json`, tells every module about the project. JSON, because Node reads it with no dependency.

```json
{
  "project": "Freeorbit",
  "team": "solo",
  "people": [
    { "name": "Ken", "handle": "ordinarylinuxuser", "roles": ["owner", "designer", "developer", "reviewer"] }
  ],
  "decisions": {
    "scope": "owner", "naming": "owner", "irreversible": "owner", "merge": "owner", "release": "owner",
    "design": "designer", "visual": "designer",
    "architecture": "developer", "approach": "developer", "library": ["developer", "owner"],
    "security": "reviewer", "data-kept": ["reviewer", "owner"], "findings": "reviewer",
    "contract-breaking": ["developer:frontend", "developer:backend"]
  },
  "lanes": false,
  "modules": ["core", "steps", "design", "testdata", "review", "e2e", "release", "stack-tauri-rust"],
  "commands": { "check": "pnpm check", "checkAll": "pnpm check --all", "run": "pnpm dev" },
  "areas": [
    { "id": "app", "prefix": "APP" },
    { "id": "uplink", "prefix": "GM" },
    { "id": "downlink", "prefix": "DR" }
  ],
  "paths": { "logs": "docs/log", "workflow": "docs/workflow", "frames": "docs/design/frames" },
  "mcp": { "tracker": null, "design": null },
  "hooks": { "session-status": true, "no-commit-on-main": true, "review-before-screens": true },
  "tools": ["claude-code", "opencode"]
}
```

- **One reader.** `core/scripts/config.mjs` loads and validates it, so no script hard-codes a path again.
- **Freeorbit's config is solo**, so Ken holds every role and its behavior is unchanged after the move. `lanes` is off, so chunks stay whole.

## Roles

Rules and skills name a role, and the config says who holds it.

- **Text names the role.** "Ask the designer", not "ask Ken". An agent says the person's name when it asks, from the config.
- **Any mix.** A person can hold several roles, and a role can have several people. A developer reviewing is normal.
- **Solo.** `"team": "solo"` gives the one person every role. Nothing is flagged for sign-off, since the driver always holds the role. The workflow runs exactly as it does today.
- **Specialties.** A role can carry a specialty after a colon, such as `developer:frontend` or `developer:backend`. A plain `developer` covers every specialty.
- **Decision kinds come from `asking.md`.** The `decisions` map gives each kind its role, so the asking list does not change, only who answers.
- **Absent role.** Ask the driver. If they do not hold the role, add `needs <role>: <question>` to the tracker or `open-questions.md` and to the pull request body, and stop only the dependent work.
- **Sign-off before merge.** A `wf:signoffs` check lists open `needs` lines on the branch. The pull-request skill will not propose a merge while any are open.
- **Verdicts follow roles.** Ledger verdicts go to a reviewer, screen-review verdicts to a designer, merges and releases to the owner.

## Tracks

Three weights of work, so the ceremony fits the change. The chunk track is today's workflow, unchanged.

| Track | For | What runs |
| --- | --- | --- |
| Quick | A docs fix, a tool fix, a typo | Branch, `check`, commit and pull request with a yes. No chunk start or end. |
| Chunk | A few whole stories | Chunk start, build, chunk end with review, screen review, ledger, log rows. Today's flow. |
| Area | A new app area or plugin | The four steps, then chunks. Today's flow. |

The agent names the track at the start and asks when it is unclear. A quick change that grows into stories moves to a chunk.

## Lanes

A chunk can be split so a frontend and a backend developer build at once, each in their own worktree, without blocking each other. A solo or full-stack project keeps today's whole chunks.

| Lane | Who | Builds | Tested against |
| --- | --- | --- | --- |
| full | any developer | the whole chunk, as today | the real app |
| contract | frontend and backend together | the API contract for the chunk's stories, and mock data for it from `tools/testdata` | a contract check |
| fe | `developer:frontend` | screens, against a mock served from the contract | the mock, frames, screen review |
| be | `developer:backend` | the service, against the contract | contract tests, synthetic data |
| integration | either, or both | wiring fe to be, removing the mock | e2e, story acceptance, screen review |

- **Order.** Contract first, then fe and be in parallel, then integration. The build order gives each chunk row a lane and what it waits on, such as `40-fe, waits on 40-contract`.
- **The contract stays fluid.** An additive change, such as a new field or call, is free: the lane that needs it adds it and the check passes.
  - A breaking change, such as a removed or renamed field, is a decision for both specialties, flagged as `needs developer:frontend` or `needs developer:backend`.
- **The stack adapter picks the format.** GraphQL SDL suits a web app with varied clients, OpenAPI a REST service, and generated typed bindings a desktop app, as Freeorbit's Tauri `bindings.ts` already is.
  - The adapter also names the mock server and the breaking-change check for that format.
- **Mocks reuse the test data.** The contract's mock answers come from the synthetic generator, as the stand-ins do today, so no lane uses real data.
- **Which checks run where.** The story-and-frame check and screen review run in fe and integration. The code review runs in every lane, on that lane's diff. E2e and story acceptance run only at integration, since only it has the whole path.
- **Two contract lanes never run at once** on the same part of the contract. The contract file has one writer at a time, as a checkout does.

## MCP slots

A slot is a capability a skill can use when an MCP server provides it, with the file fallback we use today. A project with no MCP loses nothing.

| Slot | Used by | With a server | Fallback |
| --- | --- | --- | --- |
| tracker | open questions, review findings, chunks, `needs <role>` | An issue per question or finding, labeled by chunk and role. The markdown log keeps a one-line mirror with the issue link, so grep still works. | The markdown logs, as today. |
| design | design-frames, screen-review | Read the frame from the design tool, export it to the review PNG folder. | HTML frames rendered by Chromium, as today. |

- **Adding a slot** is one config key, one paragraph in each skill that uses it, and an optional `.mcp.json` in the module.
- **Secrets never sit in the repo.** A module's MCP config takes tokens through plugin user settings marked sensitive, stored in the system keychain.
- **Skills check, never require.** A skill tests whether the slot's tools are present before using them, and falls back without asking.

## Hooks

Guards that held only once a script refused the wrong step become hooks, each on or off in the config. The git hooks stay, since OpenCode and plain git need them.

| Guard | Event | Replaces |
| --- | --- | --- |
| session-status | SessionStart prints `doc:facts status` | Remembering to run it at chunk start |
| no-commit-on-main | PreToolUse on `git commit` and `git push` | The text rule, beside the git hook that `--no-verify` skips |
| review-before-screens | PreToolUse on the screen-review skill | The guard in `screens.mjs`, earlier and for every tool |
| doc-limit | PostToolUse on a doc edit runs `doc:check` on that file | Finding a long block only at `pnpm check` |

A rule that a hook enforces can leave AGENTS.md, which shrinks what loads every turn. The Always on test decides, as today.

## Team mechanics

What changes when more than one person works at once. Solo projects keep today's behavior.

- **Logs merge by union.** `.gitattributes` marks the append-only logs `merge=union`, so rows added on two branches both land.
  - Rows edited in place, such as a ledger verdict or a build-order move, can still duplicate. `ledger.py check` and `doc:check` fail a duplicate row after a merge.
- **CI in team mode.** The init adds a workflow that runs `checkAll` on each pull request, and branch protection where the plan allows it.
- **One writer per checkout** stays. Each person's sessions use worktrees.
- **Ken's attention becomes each role's attention.** The parallel-work cost row counts questions per role, not per session.

## Step 2: the init interview

`/workflow-init` adapts the kit to a new project in a few batches of questions. It never changes the workflow's shape, only its names, commands, and modules.

1. **Look first.** Detect the stack from `package.json`, `Cargo.toml`, `pyproject.toml`, `go.mod`, and similar. Detect a git remote, CI, and existing docs.
2. **People and roles.** Solo, or who is on the team, which roles and specialties each holds, and who decides each kind. With a frontend and a backend specialty, it offers lanes.
3. **Stack.** Confirm the detected check, test, format, and run commands. Pick a stack adapter, or write a generic one from the answers.
4. **Modules and tracks.** Which modules to turn on, recommended from the project type. A library with no UI skips design and screen review.
5. **MCP and hooks.** Which slots to fill and with what server, and which guards to turn on.
6. **Areas.** The first areas and their story ID prefixes.

It then writes the config, AGENTS.md from the template with every always-on rule kept in full, the docs skeleton, `.gitattributes`, the git hooks path, and `launch.json`. `/workflow-init --update` reruns one batch later, and `/workflow-doctor` checks the config against the repo.

## Migration plan

Small chunks on the kit repo, riskiest first. Freeorbit keeps working at every step. The accepted audit themes in [workflow-audit.md](workflow-audit.md#what-changes-in-the-plan) add to K1 to K4, and W-01 and W-02 come first, in Freeorbit.

| Chunk | What | Done when |
| --- | --- | --- |
| K0. Spike | Move `commit` and `doc-find` into a plugin. Install it in Freeorbit. Load it in Claude Code and in OpenCode. | Both tools find the skill, or we know what OpenCode needs. |
| K1. Core | Kit repo, marketplace, `config.mjs`, the doc and log scripts reading config, their tests moved. | Freeorbit's `doc:facts` output is identical through the kit. |
| K2. Roles | Replace "Ken" with roles in every rule, skill, and agent. Add the solo preset and specialties. Freeorbit's config is solo. | No "Ken" left in the kit; Freeorbit asks exactly as before. |
| K3. Modules | Split into sub-chunks, one module each, in this order: K3a core (commit, pull request, handoff, `ai:sync`), K3b review, K3c the workflow docs, K3d testdata, K3e1 design, K3e2 the `stack-tauri-rust` adapter (app-testing, disk-check), K3e3 screen review with a screen-reader agent (W-17), K3f e2e, K3g release. Each skill gets its roles and is shortened as it moves. | Freeorbit runs one chunk start and end through the kit. |
| K4. Team | Split 2026-11-09: K4a guards (the blind agents' hook, secret deny rules), K4b team gates (`wf:signoffs`, the CI template, rulesets, CODEOWNERS), K4c the `merge=union` test (GitHub ignores it, a local rebase honours it), K4d decisions per area with IDs. | A test merge of two branches' log rows passes the checks. |
| K5. Lanes | Lane and waits-on in the build order, the contract lane, adapter hooks for the format, mock, and breaking-change check. | A scratch chunk runs contract, then fe and be in two worktrees at once, then integration. |
| K6. Slots | Tracker and design slots with their fallbacks. | A finding round-trips to an issue and back to the mirror line. |
| K7. Init | `/workflow-init`, `/workflow-doctor`, templates. | A scratch project on a different stack, such as a Node web app, is set up and runs a quick-track change. |
| K8. Switch | Freeorbit installs the kit and drops its local copies. | `pnpm check --all` and one real chunk pass. |
| K9. Try | `wf try`: a person opens the app at a test scenario, with the project's scenarios from its hooks, for each stack. | Freeorbit's `pnpm try` runs on it, and a web project lists and plans a scenario in the smoke run. |

## Progress

Updated 2026-11-10. The kit is at v0.29.0; Freeorbit and Atlas NX both install it.

- **Done.**
  - K0 to K4d: the spike, core, roles, every module, guards, team gates, the union test, and decisions per area (kit v0.1.0 to v0.16.0, Freeorbit PRs #75 to #94).
  - K5a tracks: quick, chunk, and area, with `wf ready` and `wf done` (v0.17.0).
  - K7a, the generic parts Freeorbit still held: the build order, tools, releasing, and AGENTS.md docs, the generated index tables (v0.18.0), the security rules and threat-model template (v0.19.0), and `wf tools`, `wf check`, and `wf hooks` (v0.20.0).
  - K7b: `wf init`, `wf doctor`, and their skills, PNG frames from a design tool, and `ai.tools` (v0.21.0, v0.22.0); the `stack-web` adapter (v0.23.0); OpenCode skills from the enabled plugins only (v0.23.1); a schema and reference doc for every setting, and the PNG frame process (v0.24.0).
  - K5b lanes (v0.25.0), and K8, Freeorbit's frame checks moved into the kit (v0.26.0).
  - macOS: `wf app` without systemd, Chrome and a font found on a Mac, and a smoke run in CI on Linux and macOS (v0.27.0).
  - K9 `wf try`: a person opens the app at a test scenario in a throwaway folder, with the project's scenarios and questions from its hooks, for Tauri and web (v0.29.0). Freeorbit's `pnpm try` runs on it.
  - The second project: Atlas NX (`Atlasnx-Pty-Ltd/atlas-nx`), a web app, was set up by `/workflow-init` on 2026-11-09. Its run found the gaps v0.22.0 and v0.24.0 closed.
- **Parked.** K6 slots (Ken, 2026-11-09), while the tracker and Figma are talked through with the team. The tracker code (K6a) is in a stash on the kit's `core/k6a-tracker`; its findings need new IDs when it resumes.
- **Next.** Atlas NX's sign-in chunk, run in lanes with its team on kit v0.27.0 or later, which also closes K8's real chunk.

## K0 result

Run 2026-11-08 with a local kit at `~/Documents/gits/freeorbit-workflow`: one `core` plugin holding `commit` and `doc-find`. Both tools load it.

| Check | Claude Code 2.1.316 | OpenCode 2.2.5 |
| --- | --- | --- |
| How it loads | Directory marketplace, installed at local scope in `.claude/settings.local.json`. Nothing in git. | A `skills` entry in `opencode.json` naming the kit's `plugins/core/skills` folder. |
| Skill names | Namespaced: `core:commit` and `core:doc-find`. The project's own `commit` is still listed beside it. | Not namespaced: `commit` and `doc-find`. The kit's `commit` replaced the project's own copy without a warning. |
| Scripts | Run from the kit checkout against the project, so an edit to the kit needs no reinstall. | The same script, run by path, works from any project root. |
| Cost | About 272 tokens loaded every session for the two skills. | Not measured. |

- **Every moved script changes one line.** Today's scripts find the repo from their own location. In the kit they use the directory the agent runs in, `process.cwd()`. K1 makes that change in each script and tests it.
- **A skill moves in one change with its project copy deleted.** Otherwise Claude Code lists two of it, and OpenCode silently uses the kit's. K3 moves skills this way, one module at a time.
- **Not tested yet:** agents in OpenCode, which today come from `pnpm ai:sync`, and hooks. K3 and K4 test them.

## Open questions

What the proposal does not settle yet. Each blocks the chunk named.

- **K1, settled.** OpenCode finds the kit through `node_modules`, installed from the public MIT repo pinned to a tag.
- **K5: first contract format.** GraphQL, OpenAPI, or typed bindings, chosen by the next project's stack. Only that one gets a mock and a check first.
- **K6: which tracker first, parked.** GitHub Issues and Linear are both built on stubs, Ken wants user stories synced for the client too, and Figma waits on the designer.
- **K7, settled.** The second stack is a web app (Atlas NX), and its adapter is `stack-web`.
