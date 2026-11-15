# Settings

Every setting in `.workflow/config.json`, what it does, its default, and why the default is what it is. A setting left out takes the default. Your editor shows the same on hover, from `.workflow/config.schema.json`; `npx wf config` prints the project's values.

This doc is written by `npx wf docs sync` from the kit. Change the kit, not this file.

## The project and its team

- **`project`**, default `""`. The project's name, as its docs and AGENTS.md show it.
- **`team`**, default `"solo"`. "solo" for one person holding every role; "team" for several, where each question goes to the role that owns it.
  - Why: Solo gives one person every role and flags nothing for sign-off.
- **`kind`**, default `"app"`. What the project is: "app", "domain-product", "data-pipeline", "integration", or "catalog". It sets which test-data layers apply, and an area can set its own `kind`, as in project-kinds.md.
  - Why: Rules come from stories in an app, but from source documents and an outside expert in a domain product (Atlas NX, 2026-11-13), so the kind says which test-data layers and steps apply.
- **`people`**, default `[]`. Each person on the team: { name, handle?, email?, roles }, with roles from `roles`, such as developer:frontend. A person who never commits has no handle.
- **`roles`**, default `["owner","designer","developer","reviewer"]`. The roles rules name. A person may hold several, and developer may carry a specialty such as developer:backend.
  - Why: Four roles cover a team of 4 to 5: one person may hold several, and developer may carry a specialty such as developer:frontend.
- **`scopes`**, default `["app","workflow"]`. The words a commit subject and a branch name start with, besides each area's id.
  - Why: A commit subject and a branch start with the part of the project they change, so the log reads at a glance; a project lists its own.
- **`areas`**, default `[]`. The parts of the product that each go through the four steps alone: { id, prefix, docs, kind }, such as { "id": "app", "prefix": "APP", "docs": "docs/app" }; kind, when set, overrides the project kind for that area.
  - Why: Each area goes through the four steps on its own, and its prefix makes story IDs, a prefix and a number, that never change.
- **`decisions`**, default `{"plans":"developer","missing-information":"owner","design":"designer","architecture":"developer","approach":"developer","scope":"owner","irreversible":"owner","library":["developer","owner"],"naming":"owner","security":"reviewer","data-kept":["reviewer","owner"],"conflict":"owner","test-data":"reviewer","findings":"reviewer","screens":"designer","merge":"owner","release":"owner"}`. Which role answers each kind of choice in the asking rules. A list means each of them.
  - Why: Each kind of choice in the asking rules goes to the role that owns its outcome, so a team knows whom to ask before work depends on it.
- **`decisionTopics`**, default `[{"id":"stack","prefix":"ST"},{"id":"design","prefix":"DS"},{"id":"workflow","prefix":"WF"}]`. Project-wide decisions files beside the areas' own, each { id, prefix }, such as stack, design, and workflow.
  - Why: Decisions that span areas need a home of their own; stack, design, and workflow covered every Freeorbit decision that was not one area's.
- **`extensions`**, default `[]`. The project's own modules that add doc:check checks and doc:facts lines: each exports checks(context) and status(context).

## docs

Where the docs live, and the limits doc:check holds them to.

- **`docs.index`**, default `"docs/README.md"`. The docs index, which lists every doc and holds the kit's generated tables.
- **`docs.workflow`**, default `"docs/workflow"`. Where the kit's workflow docs are written; the project's own parts sit inside them.
- **`docs.words`**, default `{}`. The project's own words for the index's words table, { word: meaning }, after the kit's.
- **`docs.synced`**, default `null`. The kit docs this project takes: null takes every one, [] takes none.
- **`docs.history`**, default `["docs/research/**","docs/log/review-findings*","docs/log/decisions-closed/**","docs/log/efficiency-log*"]`. Docs that record what was true then, such as research and closed findings, so their links and blocks are not checked.
  - Why: Research and closed findings record what was true then; checking their links would rewrite history.
- **`docs.held`**, default `["AGENTS.md",".claude/skills/*/SKILL.md",".claude/agents/*.md","docs/**/*.md"]`. Docs held to the block-length and date rules.
- **`docs.notHeld`**, default `["docs/log/**","docs/research/**"]`. Docs left out of those rules, such as generated pictures and logs.
- **`docs.notIndexed`**, default `[]`. Docs that need no row in the index.
- **`docs.loose`**, default `[]`. Docs whose long blocks are not counted yet, until their shortening pass.
- **`docs.blockWords`**, default `60`. A paragraph or bullet is at most this many words.
  - Why: A paragraph or bullet over 60 words stops reading at a glance; the 2026-11-04 count found blocks up to 304 words that people skipped.
- **`docs.written`**, default `["docs/log/**","docs/workflow/**"]`. Docs whose dates say when something was written, so a date after today is a slip.
  - Why: Dates in logs and workflow docs say when something was written, so one after today is a slip (2026-11-08: 105 dates a day ahead).
- **`docs.cellWords`**, default `30`. A table cell is at most this many words in one piece; longer, it becomes a lead and short bullets.
  - Why: Thirty words is one plain sentence; the 2026-11-09 decisions log had 271 rows of 60 to 110 words, read by date and too long to scan.
- **`docs.bulletWords`**, default `15`. A line in a table cell split with <br>, such as a bullet, is at most this many words.
  - Why: A bullet a reader takes in at once is a short line; 15 words keeps a split table cell scannable (2026-11-09, the screen lists).
- **`docs.looseCells`**, default `[]`. Docs whose table cells are not split yet; their cells are not counted.
- **`docs.longDecisions`**, default `[]`. Decisions files still in their long form, before their shortening pass; their cells are not counted.
- **`docs.union`**, default `["docs/log/decisions/**","docs/log/efficiency-log.md","docs/log/troubleshooting.md","docs/log/e2e-runs.md","docs/log/chunks-done.md","docs/log/questions-resolved.md"]`. Logs whose rows are only added, never edited in place, so they merge by union in .gitattributes.
  - Why: GitHub's merge ignores merge=union (tested 2026-11-09), but a local rebase onto main honours it, so rows added on two branches both land; logs edited in place, such as the ledger, stay out, since union would keep both edits.

## stories

Where the user stories are.

- **`stories.files`**, default `["docs/app/user-stories.md","docs/plugins/*/user-stories.md"]`. The story files; each `### <PREFIX>-NN.` heading in them defines a story others may cite.

## buildOrder

The build order log and its status words.

- **`buildOrder.file`**, default `"docs/log/build-order.md"`. The build order: the Areas table and the chunks not finished yet.
- **`buildOrder.done`**, default `"docs/log/chunks-done.md"`. Where a finished chunk's row moves, with what it delivered.
- **`buildOrder.groups`**, default `["In progress","Waiting","Not started"]`. The chunk groups, in order; a chunk's status puts it in one.
- **`buildOrder.stepWords`**, default `["Done","Waiting on the owner","In progress","Not started"]`. The word an Areas cell starts with, so a script can read where each step stands.
  - Why: A step cell starts with one status word so status can be read by a script, not by reading the log.

## logs

The append-only logs, by kind.

- **`logs.openQuestions`**, default `"docs/log/open-questions.md"`. Every question not settled yet, one table under the chunk it blocks, each with a Q-ID.
- **`logs.questionsResolved`**, default `"docs/log/questions-resolved.md"`. Settled questions, one table with the date and the decision each led to, so the reason behind a chunk is kept.
- **`logs.looseQuestions`**, default `[]`. Question logs still in the old bullet form, before their move into tables; doc:check fails only a ticked item in them.
  - Why: A project upgrading from the bullet form moves its questions by hand once; until then its log is listed here, so doc:check fails only a ticked item, never the old shape.
- **`logs.troubleshooting`**, default `"docs/log/troubleshooting.md"`. Every issue that took real debugging, with its symptom, cause, and fix.
- **`logs.efficiencyLog`**, default `"docs/log/efficiency-log.md"`. Real wasted effort, the change it led to, and whether the change held.
- **`logs.ledger`**, default `"docs/log/review-findings.md"`. The review ledger: open and fixed findings, written only by the code-review-ledger skill.
- **`logs.ledgerClosed`**, default `"docs/log/review-findings-closed.md"`. The record of each closed finding, looked up by its ID.
- **`logs.efficiency`**, default `"docs/workflow/efficiency.md"`. The efficiency doc, whose check reads the efficiency log.
- **`logs.decisions`**, default `"docs/log/decisions"`. The folder of decisions files, one per area and topic.
- **`logs.decisionsClosed`**, default `"docs/log/decisions-closed"`. The folder of superseded decisions, beside the active ones.
- **`logs.e2eRuns`**, default `"docs/log/e2e-runs.md"`. One row per end-to-end test run, to judge whether the tester earns its cost.

## efficiency

The efficiency check.

- **`efficiency.checkEvery`**, default `5`. The efficiency log is read whole at its check, every this many finished chunks.
  - Why: Five chunks gives enough rows to see a repeat without letting one run for a week; it is a hypothesis the check itself reviews.

## testdata

The synthetic test data: its tool, its doc, and the steps the testdata plugin runs.

- **`testdata.dir`**, default `"tools/testdata"`. The folder of the one tool that writes the project's synthetic test data.
- **`testdata.processDoc`**, default `"docs/workflow/test-data-process.md"`. The project's test-data doc: its process, its folder, and its generator.
- **`testdata.reads`**, default `[]`. Docs the blind test-data designer may read besides an area's own, such as the personas.
- **`testdata.mustCover`**, default `""`. Paths every dataset set must cover, such as a mode every story works in.
- **`testdata.commands`**, default `{}`. Shell command prefixes for route, stale, covered, index, journeys, and e2e-files; wf testdata appends the arguments.
- **`testdata.categories`**, default `[]`. The project's own rule categories, each { name, use }, after the kit's eight, such as Data markers or Stand-ins.
- **`testdata.chunkChecks`**, default `"fail"`. At wf done chunk, what an acceptance line the chunk end holds (testdata.chunkScope says which), or a product, safety, or untyped rule, that no test proves does: fail the chunk end, warn, or nothing. Craft rules are not gated, nor are check rows from before v0.69.0.
  - Why: An acceptance line no test proves is a promise nobody kept. Check rows held that job until Freeorbit had 560 for 105 stories, half cited by no code (2026-11-15); a story's own lines are a bounded list with one author. Warn eases in a project whose tests cite check IDs.
- **`testdata.chunkScope`**, default `"high"`. Which acceptance lines wf done chunk holds to a proof: high, for those tagged Risk: high or in a story tagged high as a whole, with unproven low-risk lines only counted; or all, for every line.
  - Why: Gating every line made the risk tags buy nothing: Freeorbit's open chunks had 363 unproven lines, 272 of them low-risk, and closing one chunk's 8 took 7 new tests (2026-11-15). A low-risk line is still counted, and still walked when its proof row says so.
- **`testdata.untagged`**, default `"warn"`. A rule with no Type whose category implies none: warn, or fail. Until typed, such a rule is the owner's to review and gated at chunk end.
  - Why: A Type is what lets the owner's review show only what is theirs. A rule's category gives it where it can (Data markers and Stand-ins are craft, Never sent or stored is safety), so only the rest need one.
- **`testdata.limits.lines`**, default `100`. doc:check warns for a test-data file past this many lines, about a page.
  - Why: About a page. Forty lines (2026-11-13) left Freeorbit 230 files averaging 19 lines, 49 of them 10 or fewer, and an agent opened a dozen to read one flow; at 100, its move area went from 12 files to 4 with every row kept (2026-11-14).
- **`testdata.limits.small`**, default `15`. doc:check advises folding a file in a flow area's folder under this many lines into a sibling file.
  - Why: A file under 15 lines is a heading and a few rows: it costs a read and a link for less than it holds, so it belongs in a sibling.
- **`testdata.limits.folder`**, default `150`. doc:check advises making a flow area's folder one file when its files together are under this many lines and, without the README, fit testdata.limits.lines.
  - Why: A small folder reads better as one file than as a README and its parts, but only when that file, without the README's index, still fits testdata.limits.lines; Freeorbit's merges found five folders under 150 lines whose one file would pass 100 (2026-11-14).
- **`testdata.limits.areaKB`**, default `40`. doc:check warns for a flow area, one file or a folder of files, past this many KB.
  - Why: About 10,000 tokens, the size where the route step already proposes splitting an area by dataset group.
- **`testdata.limits.fixtures.story`**, default `5`. Edge-case fixtures naming one story, across its area's folder.
- **`testdata.limits.fixtures.line`**, default `2`. Edge-case fixtures for each acceptance line tagged Risk: high, up to the story's cap, when the story has no Risk line of its own. A low-risk story gets none.
- **`testdata.limits.fixtures.area`**, default `15`. Edge-case fixtures in one flow area, a file or a folder.
- **`testdata.limits.fixtures.rule`**, default `4`. Edge-case fixtures naming one rule; past it, most are classes of one input.
- **`testdata.limits.questions`**, default `5`. The most questions one run of the designer may ask, the most important first; wf testdata delta cuts the rest.
  - Why: A story check with no cap grows with the designer's diligence, not the stories' gaps; five ranked questions fit one ask and are answered, and a longer list is skimmed.
- **`testdata.limits.propose`**, default `2`. The most acceptance lines the designer may propose for one story in one run.
  - Why: The designer may see a promise the story forgot, but it is the owner's story: two proposed lines a story keeps it a suggestion, not a second spec.
- **`testdata.limits.highShare`**, default `0.34`. doc:check warns when more than this share of an area's acceptance lines is Risk: high, from 0 to 1.
  - Why: Freeorbit tagged 60 of 105 stories high (2026-11-15), so the tier no longer said where depth goes; a third is about what money, privacy, and irreversible steps are of an ordinary app.
- **`testdata.limits.allow`**, default `{}`. Fixture caps the owner agreed to raise, by story ID, rule ID, or flow area path, each with its cap.
  - Why: A budget nothing can exceed gets worked around; an exception named here is the owner's choice, on the record.
- **`testdata.limits.loose`**, default `[]`. Test-data files, as globs, not yet split into page-sized files; their lines are not counted.

## review

The code review: its rubric, threat model, scans, and models.

- **`review.rubric`**, default `"docs/workflow/code-standards.md"`. The rules the code reviewer checks code against.
- **`review.threatModel`**, default `""`. The threat model a security review starts from; drafted at the first area's Step 3.
- **`review.reads`**, default `[]`. Docs the reviewer may read besides the rubric and the threat model; it searches the large ones.
- **`review.web`**, default `"advisory and official sources only: OSV, GitHub advisories, NVD, and package registry pages"`. Whether the reviewer may search and fetch the web, such as for an advisory.
- **`review.webDomains`**, default `[]`. The hosts the reviewer's web fetches may reach; the core plugin's guard holds it. Empty means the guard's own list.
- **`review.depFiles`**, default `["package.json","package-lock.json","pnpm-lock.yaml","yarn.lock"]`. A change to one of these, by file name, runs the dependency scans.
- **`review.diffExclude`**, default `["docs/**","**/package-lock.json","**/pnpm-lock.yaml","**/yarn.lock"]`. Globs a review leaves out of its scope and diff; lockfiles are left to the scanners.
- **`review.verify`**, default `false`. Whether a third pass tries to disprove each draft finding, on the verify model, before the reviewer sees them. Off by default.
  - Why: The security and structure passes already cite evidence for every finding, and the reviewer decides each one; a third pass to disprove them costs another full read for few drops (2026-11-13: 17 drafts, all kept).
- **`review.models.deep.review`**, default `"opus"`. The model a deep run's blind passes run on.
- **`review.models.deep.verify`**, default `"sonnet"`. The model that verifies a deep run's draft findings, when review.verify is on.
- **`review.models.light.review`**, default `"sonnet"`. The model a light run's blind passes run on.
- **`review.models.light.verify`**, default `"opus"`. The model that verifies a light run's draft findings, when review.verify is on.
- **`review.scans.every`**, default `[]`. Scans every review runs, such as for secrets.
- **`review.scans.deps`**, default `[]`. Scans run when a dependency file changed, or in a full review.
- **`review.scans.full`**, default `[]`. Scans only a full review runs, such as fuzzing.
- **`review.scans.structure`**, default `[]`. Scans that report the code's structure for the structure pass.

## ask

Ask pages: what every page leaves out by default.

- **`ask.off`**, default `[]`. Block kinds, question types, and page features every ask page leaves out, such as "table", "form", "bulk", "followups", "notify", or "motion". A page brings one back with its own "on".

## design

The design frames: where they live, how they are made, and the sizes they are checked at.

- **`design.source`**, default `"html"`. "html": frames are HTML the kit renders and checks. "png": pictures exported from a design tool, such as Figma.
  - Why: Some designers draw in HTML beside the code, others only in a design tool; with png the exported pictures are the frames, and the storyboard and screen review work the same.
- **`design.doc`**, default `"docs/design/frames.md"`. The project's frames doc: its areas, shared pieces, shell, and look.
- **`design.frames`**, default `"docs/design/frames"`. The HTML frames, as <frames>/<area>/<section>/<frame>.html; unused with design.source png.
- **`design.review`**, default `"docs/design/review"`. The frames' pictures, as <review>/<area>/<section>/<frame>.png: rendered from HTML, or exported from the design tool.
- **`design.built`**, default `"docs/design/built"`. The built app's Default picture of each screen, as <built>/<area>/<screen>.png. wf screens --accept copies them while the board shows screenshots, and they are committed so CI's board sync uploads them.
- **`design.shared`**, default `"shared"`. The folder under the frames that holds shared styles, not an area.
- **`design.screens`**, default `"design/screens.md"`. Each area's screen list, under its docs folder.
- **`design.size`**, default `[1280,800]`. The size a frame is drawn at, [width, height]. With design.source png it is the size the frames are exported at, and a website opens at it.
  - Why: 1280 by 800 is a common laptop window and the size the Freeorbit frames were drawn and reviewed at; a frame is a still picture of one window.
- **`design.check.sizes`**, default `[[1280,800],[800,560]]`. Each window size the checker opens every frame at.
  - Why: The drawing size and a small window, 800 by 560, so a layout that only works wide is caught before the app is built (from Freeorbit's smallest-window story).
- **`design.check.page`**, default `".content"`. The page area, which scrolls up and down but never sideways.
- **`design.check.skip`**, default `".overlay"`. Boxes inside this are not checked for clipping, such as a dialog's overlay.
- **`design.check.narrowBelow`**, default `1100`. Below this width, panes grow instead of scrolling, so a cut there is a fault.
  - Why: Wide frames draw a scrolling list as a pane cut at the bottom on purpose; below 1100 wide, panes grow instead, so a cut there is a fault.
- **`design.font`**, default `"/usr/share/fonts/noto/NotoSans-Bold.ttf"`. The font for an annotated sheet's labels and numbers; when the file is not here, a bold font found on this computer, else ImageMagick's own.
- **`design.browser`**, default `""`. The browser the frame renderer, the frame checker, the annotator, and the web driver run. Empty finds Chromium or Chrome on the PATH, or in macOS's Applications folder.
- **`design.kinds`**, default `{}`. The project's own kinds of mark on a question sheet, { name: { color, word, use } }, after the kit's five.
  - Why: A mark's colour means one thing in every picture; the kit's five cover most questions, and a project adds its own rather than changing one.
- **`design.base`**, default `"main"`. The branch frames are compared against, so a change lists only the frames it touched.

## app

How the agent runs and drives the app, for screenshots, the screen review, and the end-to-end tester.

- **`app.runner`**, default `"auto"`. "auto": systemd user units where `systemd-run --user` works, else detached process groups. "systemd" or "process" picks one.
  - Why: systemd units give the memory cap and the journal on Linux; macOS has no systemd, so auto falls back to process groups with the time limit kept and no memory cap.
- **`app.kind`**, default `"tauri"`. "tauri": the debug binary and Vite, through WebKit's inspector. "web": the project's servers, then Chromium.
- **`app.doc`**, default `""`. The project's app-testing doc: its checks, test data, test services, and stubs.
- **`app.name`**, default `""`. Names the driver's units and its state folder, /tmp/<name>-agent.
- **`app.binary`**, default `""`. Tauri only: the debug binary, from the project root.
- **`app.bundleId`**, default `""`. Tauri only: the identifier the app's data folder is named after.
- **`app.vite.cwd`**, default `"."`. The folder Vite runs in, from the project root.
- **`app.vite.command`**, default `["pnpm","vite","--port","1420","--strictPort"]`. The command that starts Vite, as a list of words.
- **`app.vite.url`**, default `"http://localhost:1420/"`. The address Vite serves, which the driver waits for.
- **`app.memoryMax`**, default `"1500M"`. The memory cap each unit the driver starts runs under.
  - Why: A runaway page once used all of a VM's memory and froze the machine; 1500 MB holds a Tauri debug app with room, and the cap stops a loop before the desktop does.
- **`app.runtimeMaxSec`**, default `900`. Each unit stops itself after this many seconds, if a turn leaves it running.
  - Why: An agent's app left running after a turn stops itself in 15 minutes, longer than any one test run.
- **`app.inspectorPort`**, default `9333`. Tauri only: instance N's WebKit inspector listens on this port plus N.
- **`app.instanceEnv`**, default `"WF_APP_INSTANCE"`. The variable that picks a second app instance, for parallel screen reviews.
- **`app.sizeEnv`**, default `""`. Tauri only: the variable the app reads its window size from, for start --size.
- **`app.hooks`**, default `""`. The project's module with prepare(ctx) and stop(ctx), run before the app starts and after it stops; wf try also reads scenarios(ctx), and asks, plan, and files if there.
- **`app.try.command`**, default `["pnpm","tauri","dev"]`. The command that opens a Tauri app for a person, run from the project root with the scenario's folder as XDG_DATA_HOME.
- **`app.try.home`**, default `""`. Where each scenario's throwaway folder goes, one folder a scenario; empty is ~/.cache/<app.name>-try.
- **`app.databases`**, default `{}`. What `wf app db <name>` reads: for tauri a file under the app's data folder, `*` standing for the name; for web a psql address.
- **`app.web.url`**, default `""`. The address Chromium opens.
- **`app.web.servers`**, default `[]`. The servers behind it, each { name, command, cwd?, url?, env? }; one with a url is waited for, and one already answering is used as it is.
- **`app.web.debugPort`**, default `9444`. Instance N's Chromium debugging port is this plus N.
- **`app.web.size`**, default `null`. The viewport a run opens at; unset, the frame size (design.size).
- **`app.web.sizes`**, default `{"desktop":[1440,900],"tablet":[768,1024],"mobile":[390,844]}`. Named viewports for start --size and the size step, { name: [width, height] }.
  - Why: A website is used at many widths; desktop, tablet, and mobile are common device sizes (a 1440-wide laptop, a portrait tablet, a 390-wide phone), and a project changes or adds its own.
- **`app.web.headless`**, default `true`. Whether Chromium runs without a window.
  - Why: An agent reads the page and its pictures, not the screen, so a headless browser leaves the person's desktop alone; turn it off to watch a run.
- **`app.web.sandbox`**, default `true`. Whether the web driver's Chromium runs with its sandbox; turn it off only where the system forbids it. The design tools' renders always run without it.
  - Why: Chromium's sandbox keeps a page's code away from the computer; Ubuntu 24.04 runners forbid the user namespaces it needs, so CI turns it off there and nowhere else. It covers the web driver only.

## release

Versions, tags, and the release workflows.

- **`release.doc`**, default `""`. The project's release runbook: its branches, keys, build, what runs where, and what comes after the tag, such as deploying it.
- **`release.commands`**, default `{}`. Shell command prefixes for next, check, set, and verify; wf release appends the arguments. Without next, the kit's own lists the versions from the tags, by tagPrefix and preRelease.
- **`release.workflows.build`**, default `""`. Runs on the tag push; empty, there is no build to watch.
- **`release.workflows.sign`**, default `""`. Signs the build and stages a draft release; empty, nothing is signed.
- **`release.workflows.publish`**, default `""`. Publishes the draft; empty, the release ends at the tag and the runbook's next step.
- **`release.prepare.preRelease`**, default `true`. Pre-releases go through a prepare pull request; false tags them straight from main.
- **`release.prepare.stable`**, default `true`. Stable versions go through a prepare pull request; false tags them straight from main.
- **`release.notes`**, default `"changelog"`. Where the release notes go: "changelog", written under ## Unreleased in the prepare pull request, or "github", published on the tag's GitHub Release after the tag, on the releaser's yes. A kind release.prepare turns off puts its notes on the GitHub Release either way. The skill drafts them the same way in both.
  - Why: Notes in the changelog travel with the code and are reviewed in the prepare pull request; a project that tags straight from main, or whose users read GitHub's releases, can keep them there instead.
- **`release.changelog`**, default `"CHANGELOG.md"`. The changelog the release notes are written in.
- **`release.tagPrefix`**, default `"v"`. A tag is <tagPrefix><version>.
- **`release.preRelease`**, default `"-rc."`. What a pre-release version holds, such as 0.2.0-rc.1.

## e2e

The blind end-to-end tester.

- **`e2e.testerModel`**, default `"sonnet"`. The model the e2e-tester runs on.
  - Why: Walking journeys and reading page text is steady, long work that Sonnet does well; every draft is replayed by the main session before it counts.
- **`e2e.journeysPerAgent`**, default `8`. Journeys one tester walks, so its context stays small; more go to further testers, one after another.
  - Why: About eight journeys filled a tester's context in the 2026-11-06 Uplink run (76k to 135k tokens a walk); more made later journeys less careful.
- **`e2e.reads`**, default `[]`. Docs the tester may read besides its area's own, such as the app-testing doc for the commands, the stubs, and the project's own app steps, such as moving a dev-only clock.

## screens

The screen review: which screens a change reaches, and how they are shot.

- **`screens.scope`**, default `""`. The project's module whose lists({ root, config, state, screens }) gives the light and deep lists.
- **`screens.scenarios`**, default `""`. A shell command that prints the test-data scenario names, one a line.
- **`screens.build`**, default `""`. A shell command run once before a run shoots, such as building the test-data tool.
- **`screens.stress`**, default `{}`. The stress look: data attributes put on the page's root element, such as { "appearance": "light" }. Empty: no stress look, and --stress stops.
- **`screens.narrow`**, default `""`. The narrow viewport, shot as the whole page, such as "800x560". Empty: no narrow picture, and --narrow stops.
- **`screens.jobsMax`**, default `8`. At most this many apps shoot at once.
  - Why: Eight apps at once measured fastest on an 8-core machine (2026-11-09: 8 and 10 tied); more only adds memory.
- **`screens.display`**, default `"kwin"`. Parallel apps each get a virtual display: "kwin" (kwin_wayland --virtual), or "none" for one app on the person's screen.
- **`screens.readerModel`**, default `"sonnet"`. The model the screen-reader agent runs on.
  - Why: Reading a picture pair for differences is triage the main session checks; Sonnet does it well for less, and the main session reads every flag in full.
- **`screens.headless.review`**, default `null`. For a chunk-end --light or --deep run: true headless, false on the person's screen, null app.web.headless.
- **`screens.headless.build`**, default `null`. For named screens, --chunk, or --all while building: true headless, false on the person's screen, null app.web.headless.

## disk

The disk check: when it cleans, and what.

- **`disk.minimumGb`**, default `10`. Below this much free space, the check cleans the leftovers.
  - Why: 10 GB holds one more Rust debug build and its tests; below it a build can fail midway with No space left on device.
- **`disk.leftovers`**, default `[".cache/view","target/tmp"]`. Step 1: test output nothing uses again.
- **`disk.recreate`**, default `[".cache/view"]`. Leftover folders made again, empty, after step 1.
- **`disk.incremental`**, default `["target/debug/incremental","target/release/incremental"]`. Step 2: incremental build data.
- **`disk.stale.dirs`**, default `["target/debug/deps"]`. The folders step 3 looks in.
- **`disk.stale.days`**, default `7`. A file untouched this many days is stale.
  - Why: A dependency change leaves old binaries behind under new names; a week keeps what any current branch still links, and cargo rebuilds the rest from local sources.
- **`disk.busy`**, default `["cargo","rustc"]`. Processes that mean a build is running, so steps 2 and 3 wait.
- **`disk.report`**, default `["target","node_modules",".git"]`. Folders listed with their sizes when the disk is still short.

## github

What GitHub holds: the plan, the files wf github sync writes, and the ruleset it prints.

- **`github.plan`**, default `"free"`. The hosting plan: free, pro, team, or enterprise; it decides whether GitHub can hold the branch rules.
  - Why: Rulesets and branch protection need a public repository or a paid plan, so the plan decides whether main is held by GitHub or only by the local git hooks.
- **`github.public`**, default `false`. Whether the repository is public, which also lets a free plan hold rulesets.
- **`github.prTemplate`**, default `false`. Write the pull request template, with its sign-off lines.
- **`github.issueTemplates`**, default `false`. Write the issue templates.
- **`github.codeowners`**, default `false`. Write CODEOWNERS from the people and their roles.
- **`github.checkWorkflow`**, default `false`. Write the check workflow, which runs github.check on each pull request.
  - Why: Off by default: private Actions minutes are capped on the free plan, and a full check can need a whole toolchain; the local gates run it before every pull request.
- **`github.dependabot`**, default `false`. Write the Dependabot config.
- **`github.check.command`**, default `""`. The command the check workflow runs, such as npx wf check --all.
- **`github.check.setup`**, default `[]`. Shell steps before it, such as installing a toolchain.
- **`github.adminBypass`**, default `false`. Let organization admins merge a pull request past the ruleset, never push, for a team whose only reviewer would otherwise approve their own.
  - Why: GitHub never lets an author approve their own pull request, so a team with one reviewer could not merge that reviewer's work; init turns it on only then. It names organization admins, so it fits an organization's repository, and it lets them merge a pull request, never push.

## tracks

The quick, chunk, and area tracks that wf ready and wf done check.

- **`tracks.check`**, default `""`. The project's quick check, for the quick track.
- **`tracks.fullCheck`**, default `""`. The project's whole check, for the chunk track, run before its pull request.
- **`tracks.quickPaths`**, default `["docs/**","**/*.md","tools/**",".claude/**",".opencode/**",".workflow/**",".github/**"]`. A quick change stays within these paths; one that reaches further is a chunk.
  - Why: Docs, tools, and the workflow's own files change no story or screen, so a fix there needs no chunk start, review, or screen check; anything else is a chunk.
- **`tracks.notQuick`**, default `["docs/**/test-data/**"]`. Paths inside the quick ones that still make a change a chunk, as do the story files.
  - Why: A test-data spec is a doc, but the generator's stamp test reads it, so a one-cell edit there failed the full check (2026-11-10, Freeorbit PR #94); such a change takes the chunk track.

## check

The project's checks for wf check.

- **`check.steps`**, default `[]`. The checks, in order: { name, command, slow?, paths? }. A slow step runs only with --all. A step with paths, globs such as ["infra/**"], runs only when the branch changes a matching file since its merge-base with design.base, or prints SKIP. --all runs it, as does a clone with no base, saying why.
  - Why: Each project's checks differ by stack, so the kit runs the list and the project names its steps; slow ones wait for --all so a check while working stays quick.
- **`check.logs`**, default `".cache/check"`. Where each step's output is saved.

## lanes

Lanes split one chunk so a front-end and a back-end developer build at once, against a shared contract.

- **`lanes.names`**, default `["contract","fe","be","integration"]`. The lane names a chunk row may end in, such as CH-01-fe.
  - Why: A contract first, then the front end and the back end at once, then integration: the order that lets two developers build one chunk without waiting on each other.
- **`lanes.contract.file`**, default `""`. The contract file, such as an OpenAPI document; it has one writer at a time.
- **`lanes.contract.check`**, default `""`. A shell command that fails when the contract is not valid; every lane's wf done runs it.
- **`lanes.contract.mock`**, default `""`. A shell command that serves a mock of the contract from the synthetic test data, for the front-end lane.
- **`lanes.contract.breaking`**, default `""`. A shell command that fails when the contract breaks the base branch's, such as a removed field; a breaking change needs both specialties' agreement.

## branches

The branch rules the git hooks hold.

- **`branches.protected`**, default `["main","release/\\d+\\.\\d+"]`. Branches nothing is committed or pushed to directly, as patterns matched whole.
  - Why: The base stays releasable and a release line takes only fixes, so both change only through pull requests (branches.md).
- **`branches.slugMax`**, default `40`. A branch's slug, after its scope, is at most this many characters.
  - Why: Forty characters keeps a branch name readable in a list and a prompt.

## ai

The agent tools the team uses.

- **`ai.tools`**, default `["claude","opencode"]`. "claude" (Claude Code) and "opencode"; wf ai:sync writes OpenCode's files only when it is listed.
  - Why: Claude Code reads the kit's plugins directly; OpenCode needs generated agent and command files, which only a team using it should carry.

## hooks

The kit's Claude Code hooks.

- **`hooks.blindness`**, default `true`. The core plugin's guard keeps the blind agents to what their prompts allow.

## growth

How doc:facts measures the instructions and docs an agent loads.

- **`growth.always`**, default `["AGENTS.md"]`. Files every chat loads, such as AGENTS.md.
- **`growth.prompts`**, default `[".claude/skills/*/SKILL.md",".claude/agents/*.md"]`. Skill and agent prompts.
- **`growth.docs`**, default `["docs/**/*.md"]`. The docs counted.
- **`growth.notDocs`**, default `["docs/research/**"]`. Docs left out of the count, such as research.
- **`growth.largeDoc`**, default `15000`. A doc over this many bytes is large, read by section.
  - Why: 15,000 bytes is about 4,000 tokens, the point where reading a doc whole costs more than searching it.
- **`growth.largePrompt`**, default `10000`. A prompt over this many bytes is large, to be split.
  - Why: A skill or agent over 10,000 bytes loads about 2,500 tokens each time it runs; split reference parts out.

## board

The client's board, which shows each story, its status, and its acceptance lines; the repo writes and the board only shows.

- **`board.provider`**, default `"monday"`. The board service; "monday" is the only one.
- **`board.boardId`**, default `""`. The board's number, from its address: the client's shareable board. Empty turns the wf board commands off.
- **`board.tokenEnv`**, default `"MONDAY_API_TOKEN"`. The environment variable holding the API token; the token itself is never in config.
  - Why: The token is a person's own monday API token, so it lives in an environment variable, a gitignored .env, or a CI secret, never in a committed file.
- **`board.apiVersion`**, default `"2026-10"`. The monday API version every call sends.
  - Why: monday retires a version about a year after it is current; 2026-10 was current at the 2026-11-10 trial, so a pin keeps a call's shape from changing under the kit.
- **`board.branch`**, default `"main"`. The branch whose pushes run the board-sync workflow that wf github sync writes.
- **`board.environment`**, default `"board"`. The GitHub Environment holding the token, with its deployment branches limited to board.branch.
  - Why: A repository secret is readable by a workflow on any branch a team member pushes; an environment whose deployment branches are only board.branch is not (the owner's call, 2026-11-10).
- **`board.columns.storyId`**, default `"story_id"`. The text column holding the story ID, by which sync finds an item.
- **`board.columns.area`**, default `"area"`. The text column holding the area's id.
- **`board.columns.status`**, default `"wf_status"`. The status column holding the story's status.
- **`board.columns.chunk`**, default `"chunk"`. The text column listing the chunk rows that hold the story.
- **`board.columns.story`**, default `"story"`. The long-text column holding the story's "As a…" sentence.
- **`board.columns.pr`**, default `"pr"`. The link column for the pull request that finished the story; filled from CI later.
- **`board.columns.owner`**, default `"owner"`. The people column for who owns the story, assigned by hand on the board; setup makes it and sync never touches it.
- **`board.columns.clientReview`**, default `"client_review"`. The status column where the client and the team say whether a story is approved; setup makes it once, and sync never reads or writes it.
- **`board.columns.frames`**, default `"frames"`. The file column holding each frame picture whose screen-list row names the story, while board.show.frames is on; sync owns it.
- **`board.columns.screenshots`**, default `"built_screens"`. The file column holding the built screen of each screen-list row that names the story, once the story is Built, while board.show.screenshots is on; sync owns it.
- **`board.titles.storyId`**, default `"Story ID"`. The Story ID column's title.
- **`board.titles.area`**, default `"Area"`. The Area column's title.
- **`board.titles.status`**, default `"Build"`. The build status column's title, and its view's name.
  - Why: Build sits beside the client's Client review, so neither is a bare Status.
- **`board.titles.chunk`**, default `"Chunk"`. The Chunk column's title.
- **`board.titles.story`**, default `"Story"`. The Story column's title.
- **`board.titles.pr`**, default `"PR"`. The PR column's title.
- **`board.titles.owner`**, default `"Owner"`. The Owner column's title.
- **`board.titles.clientReview`**, default `"Client review"`. The Client review column's title, and its view's name.
- **`board.titles.frames`**, default `"Frames"`. The Frames column's title.
- **`board.titles.screenshots`**, default `"Built screens"`. The Built screens column's title.
- **`board.statuses.drafting`**, default `"Drafting"`. The label while the area's Stories step is not done.
- **`board.statuses.backlog`**, default `"Backlog"`. The label for a story in no chunk.
- **`board.statuses.planned`**, default `"Planned"`. The label for a story whose chunk rows have not started.
- **`board.statuses.inProgress`**, default `"In progress"`. The label once any of a story's chunk rows has started, until every one is done.
- **`board.statuses.checking`**, default `"Checking"`. The label when every row is waiting or done, and one is waiting.
- **`board.statuses.done`**, default `"Built"`. The label when every chunk row holding the story is in the done list: built, while Client review says whether the client approves.
  - Why: The repo knows when a story is built, not when the client accepts it, so the last build label says Built and the client's own Client review column says when it is done (the owner's call, 2026-11-11).
- **`board.reviewLabels`**, default `["Not ready","Ready for review","Approved","Changes requested"]`. The Client review column's labels when setup --create makes it; after that, people add their own, and setup never checks them.
- **`board.reviewDone`**, default `"Approved"`. The Client review label marked done when setup --create makes the column.
- **`board.frameMaxBytes`**, default `5000000`. The largest frame or screen picture sync uploads, in bytes; a bigger one is skipped with a note.
  - Why: A frame picture is a screenshot of one screen, well under a megabyte; 5 MB leaves room and stops a stray large file reaching the client, far under monday's own 500 MB.
- **`board.screenshots.rows`**, default `"all"`. "all": every screen-list row naming the story, Frame and Screen rows. "framed": Frame rows only.
  - Why: Every screen-list row naming a story is a screen the client may ask about; the owner can drop the rows with no frame if a story's count gets too long (the owner's call, 2026-11-11).
- **`board.retiredGroup`**, default `"Retired"`. The group a removed story's item moves to; nothing on the board is deleted.
- **`board.bot.name`**, default `"Orbit"`. The name the bot signs its comments with, such as Orbit.
  - Why: The bot posts with the owner's own token, so a name of its own tells the client its friendly, automated replies from the owner's (the owner's call, 2026-11-11).
- **`board.show.deliveryNotes`**, default `true`. An update on each story's item when its chunk is done, from the done list.
- **`board.show.frames`**, default `true`. The frame pictures on the item, in the Frames column.
- **`board.show.screenshots`**, default `true`. The built screens on the item, in the Built screens column, once the story is Built.
  - Why: A screenshot shows what was built, so it waits for Built: a story still being built would show the client a half-done screen (the owner's call, 2026-11-11).
- **`board.show.clientQuestions`**, default `true`. Open questions the client answers, as updates on their stories.
- **`board.show.analysisSamples`**, default `false`. Synthetic analysis output, for a product that makes it.
  - Why: Synthetic analysis output can read as real results to a client, so the owner turns it on only for a product that makes it.
