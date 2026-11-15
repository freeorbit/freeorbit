# Open questions

Every question the app and its plugins have not settled, in one table under the chunk it blocks, or under "Not tied to a chunk yet": design, product, test data, and things to check. Do not treat one as a decision. Add one with `npx wf question add`. When the role in Needs answers, the answer goes in [decisions](decisions/), and `npx wf question resolve` moves the row to [the resolved questions](questions-resolved.md) with the date. A chunk's row is in [build-order.md](build-order.md#chunks). Search for a Q-ID, a chunk number, or a word, and read only that section.

## 19j: Update host

| ID | Question | Needs | From | Story | Raised |
| --- | --- | --- | --- | --- | --- |
| Q-042 | Which domain, and what serves the update files? | owner | developer | APP-38 | 2026-11-03 |

- **Q-042.** The update address is on a domain Ken owns (D-ST-025). Ken has a home server and a domain, and may buy a separate domain after the rename.
  - Once the repo is public, GitHub's own `releases/latest/download/latest.json` is another option, with no server to run. It would need `latest.json` to carry full addresses, and would tie every shipped copy to GitHub and the repo name.
  - Ken decides when 19j starts. 19j sets `UPDATE_ADDRESS` and `UPDATE_PUBLIC_KEY` in `apps/desktop/src-tauri/src/commands/update.rs`. Until then the app says it cannot update itself yet.

## 36: Looks and themes

| ID | Question | Needs | From | Story | Raised |
| --- | --- | --- | --- | --- | --- |
| Q-043 | What is the Freeorbit look's direction? | designer | owner | none | 2026-11-08 |
| Q-044 | Where are community looks and themes hosted, and who reviews them? | owner | owner | none | 2026-11-08 |
| Q-045 | Should frames be drawn from the ui-kit, so each piece has one copy? | developer | owner | none | 2026-11-08 |
| Q-046 | What file format does a look or theme use, and may a look name an icon set? | developer | owner | none | 2026-11-08 |

- **Q-043.** Ken's idea is the vision and a space theme, with no references yet. Comes back at its Step 2.
- **Q-044.** Alongside the plugin catalog's open question (Q-075). Step 3.
- **Q-045.** For now `frame.css` reads the same tokens (D-DS-031). Step 3, once 36a shows how much drift is left.
- **Q-046.** Such as the W3C design tokens format or our own TOML. Step 3.

## 38j3

| ID | Question | Needs | From | Story | Raised |
| --- | --- | --- | --- | --- | --- |
| Q-106 | With the assistant panel open on a scanned service, should the detail pane scroll or reflow, so No guide yet and the status buttons are not cut off? | designer | developer | GM-29 | 2026-11-13 |
| Q-107 | gm-accounts-tell-draft shows Connect to your new mailbox first and 0 picked on gmail-ask-notify, where the frame has 12 picked: which state should it start from? | designer | developer | GM-30 | 2026-11-13 |
| Q-121 | Should Retire's strip start with the final Takeout backup's date, as gm-finish draws, before the count still to do? | designer | developer | GM-22, GM-23 | 2026-11-15 |
| Q-122 | The open service's guide: the Edit pencil, where the no-guide explainer sits, Edit guide on a task no source covers, and a help-page button. Which way for each? | designer | developer | GM-16, GM-31, GM-34 | 2026-11-15 |
| Q-123 | The assistant's look: suggested prompts under a reply, the footer and topic words, the replace-guide note's size, and the question as a bubble. Redraw the frames to the app? | designer | developer | GM-05, GM-29, APP-29 | 2026-11-15 |
| Q-130 | Should the checklist head follow the frame: a Reorder arrows icon, Suggested first on the first group, and Add a service under the last group? | designer | developer | GM-15, GM-18, GM-34, APP-37 | 2026-11-15 |

- **Q-121.** gm-finish. GM-23.4 asks only for the count still to do, with a link, which the app shows; GM-22 marks the backup done but no line puts its date on Retire. 38j3 moves the backup and retire days to the app's today, so ask then.
- **Q-130.** gm-accounts, and the help line on app-handover-sent. GM-34.7 asks the help to say the suggestion is only a suggestion: the app's "Groups, the order, and the task tags are a suggestion" says so; the frame's older line does not name the tags. GM-15 and GM-18 name no control shape.
- **Q-122.** gm-accounts-task-gap, -no-guide, -other-emails, -unsubscribe, -help-hidden, -own-guide. The Chase help button shows only when the guide has a help link, so its absence is test data. GM-16 and GM-31 name no layout.
- **Q-123.** gm-ai-reply, gm-ai-tool-ask, gm-confirm-replace-guide, gm-accounts-ai-why. GM-05.3 asks for a few suggested prompts with AI on, which the app shows and the frames do not; the rest is wording and size. Lean: redraw the frames.

## 38h

None.

## 37b

| ID | Question | Needs | From | Story | Raised |
| --- | --- | --- | --- | --- | --- |
| Q-113 | What is the largest cap the Guides run field takes, and is a cap past it, or below a cent such as 0.001, refused or rounded? | owner | developer | GM-37 | 2026-11-14 |

## 38j2

| ID | Question | Needs | From | Story | Raised |
| --- | --- | --- | --- | --- | --- |
| Q-116 | Move's header pill reads Checked once the copy is checked, while Forward and Filters are still open; the frames keep In progress. Which? | designer | developer | GM-10, GM-11 | 2026-11-15 |
| Q-117 | On the connect form, should Allow and connect be dimmed with no password, name the provider in a refused line, and bold the sample password, as the frames do? | designer | developer | GM-07, GM-26 | 2026-11-15 |
| Q-118 | Should Move's folder table be one bordered table with status icons, and the copy box give a time estimate, as gm-move and gm-move-imap-ready draw? | designer | developer | GM-07 | 2026-11-15 |
| Q-119 | gm-overview-waiting asks for Google's forwarding code in the app; GM-11 says the app never reads it. Redraw the frame to the app's Move block? | designer | developer | GM-11, GM-18 | 2026-11-15 |

- **Q-116.** gm-move-forward, gm-move-forward-on, gm-move-filters, gm-move-filters-none. No acceptance line names the pill; GM-10 makes Check the copy a step of its own. Lean: the frames, In progress until Move's last step, since Forward and Filters are still to do. From [the screen review](../research/screen-review-2026-11-15.md), 2026-11-15.
- **Q-117.** gm-prepare-imap, gm-move-connect, gm-move-connect-refused, gm-prepare-imap-refused. GM-26.3 asks a refused password to show the app-password shape, which the Gmail line does and the Fastmail line does not; 38j refuses an empty password before connecting, which fits a dimmed button. 38j2 splits ConnectForm (MOD-172), so ask then. The refused field's danger border was a fault, fixed in 38p.
- **Q-118.** gm-move, gm-move-imap-ready. GM-07.1 and GM-07.2 ask for the folders and folder and overall progress, which both show; no line asks for icons or an estimate. An estimate needs a measured speed, which the app does not keep. gm-move-check-imap's "Archived 1 fewer" box is not in gmail-copied-live either: the screens' GreenMail refuses nothing.
- **Q-119.** gm-overview-waiting. GM-11.7: forwarding is always my own mark, and the app does not read Google's confirmation mail, so the frame's Enter the code and Retry the folder are older than the story. Lean: redraw the frame.

## 37a

| ID | Question | Needs | From | Story | Raised |
| --- | --- | --- | --- | --- | --- |
| Q-129 | Settings' Assistant: Where it runs as plain text when there is one place, and the Updates, Appearance, and Cloud service sections the frames do not draw. Redraw the frames? | designer | developer | APP-12, APP-13, APP-17 | 2026-11-15 |

- **Q-129.** app-settings-ai-none, -ollama, -local, -remote, -cloud. APP-12, APP-13, and APP-17 name no control shape. The Updates, Appearance, and Cloud service sections came after the frames. 37a builds Claude into Settings, so the frames are redrawn then.

## Not tied to a chunk yet

| ID | Question | Needs | From | Story | Raised |
| --- | --- | --- | --- | --- | --- |
| Q-047 | Are the providers' privacy and encryption lines right? | owner | developer | none | 2026-10-30 |
| Q-048 | Should a mailbox domain with accented or non-Latin letters be accepted? | owner | developer | none | 2026-10-30 |
| Q-049 | What does the setup step show when the provider snapshot is missing? | owner | developer | none | 2026-10-30 |
| Q-050 | Are the per-provider signup notes right? | owner | developer | none | 2026-10-30 |
| Q-051 | What is Mailfence's signup page? | owner | developer | none | 2026-10-30 |
| Q-052 | Which Proton and Tuta pages take the mail, vCard, and iCal files? | owner | developer | none | 2026-10-30 |
| Q-053 | Are the IMAP servers, app-password pages, and plan limits right? | owner | developer | none | 2026-10-30 |
| Q-054 | When does the Takeout generator's mail get Spam, Trash, and the flags? | developer | developer | none | 2026-10-30 |
| Q-055 | Does a restore or a folder move finish on Windows? | developer | developer | APP-18, APP-21 | 2026-10-30 |
| Q-056 | Does an update work from one real AppImage to the next, and on Windows? | developer | developer | none | 2026-10-30 |
| Q-057 | What happens to the data of a Dealphabet `v0.1.0-rc.1` install? | owner | developer | none | 2026-11-03 |
| Q-058 | Do a first install, an update, and the restart work on a real Windows? | developer | developer | none | 2026-11-03 |
| Q-059 | When is `main` protected, and with which rules? | owner | developer | none | 2026-11-03 |
| Q-060 | Does the assistant work in the Windows build and on a graphics card? | developer | developer | none | 2026-10-31 |
| Q-061 | Should the app check disk space before a model download? | owner | developer | none | 2026-10-31 |
| Q-062 | Which model file formats may a user bring? | developer | developer | none | 2026-10-30 |
| Q-063 | What may the assistant see beyond what a pressed control adds? | owner | developer | none | 2026-10-30 |
| Q-064 | How well does a real model compare, explain, and draft? | developer | developer | none | 2026-11-01 |
| Q-065 | Do real models and tools give proposals reliably? | developer | developer | none | 2026-11-01 |
| Q-066 | Which search server do the user docs suggest? | owner | developer | none | 2026-11-03 |
| Q-067 | Should one plugin use a local model for one control and a cloud one for another? | owner | owner | none | 2026-11-02 |
| Q-068 | Are chunk 20e's assumptions right? | owner | developer | none | 2026-11-01 |
| Q-069 | When, and with what budget, do the kit evals run? | owner | owner | none | 2026-11-08 |
| Q-070 | Which plugins come after Downlink? | owner | owner | none | 2026-11-08 |
| Q-071 | When are the test-data slips the area split found fixed? | developer | reviewer | none | 2026-11-07 |
| Q-072 | Should the reminder, complaint, and ID reply be rewordable too? | owner | developer | DR-20 | 2026-11-06 |
| Q-073 | How does the Settings Reach scroll to the Assistant group? | developer | developer | none | 2026-11-06 |
| Q-074 | Which of the 87 unbuilt Gmail edge fixtures get built? | owner | developer | GM-31 | 2026-11-02 |
| Q-075 | When is the app open sourced, under which license, and how are community plugins trusted? | owner | developer | APP-28 | 2026-10-30 |
| Q-076 | Should there be a community catalog of service guides? | owner | developer | none | 2026-10-30 |
| Q-077 | Where can a user send a found link for review? | owner | developer | GM-31 | 2026-10-30 |
| Q-078 | How does theme import work? | designer | developer | APP-26 | 2026-10-30 |
| Q-079 | Are Downlink's letters and deadline rules right against the law? | owner | developer | none | 2026-11-04 |
| Q-080 | How does Downlink tell the user a deadline passed while the app is closed? | owner | developer | DR-01 | 2026-11-04 |
| Q-081 | How do the EU regulators and the ICO count the month? | owner | developer | none | 2026-11-04 |
| Q-082 | How wrong may GM-02's estimate be? | owner | developer | GM-02 | 2026-10-30 |
| Q-083 | Proton Mail: do signup and the three imports work? | owner | developer | none | 2026-10-30 |
| Q-084 | Tuta: do signup and the three imports work, and does it take an mbox? | owner | developer | none | 2026-10-30 |
| Q-085 | Fastmail: do an app password, connect, copy, and count work? | owner | developer | none | 2026-10-30 |
| Q-086 | Zoho Mail: do an app password, connect, copy, and count work? | owner | developer | none | 2026-10-30 |
| Q-087 | Mailfence: do signup, an app password, connect, copy, and count work? | owner | developer | none | 2026-10-30 |
| Q-088 | Does the catalog tool's scan work on a real Takeout? | owner | developer | none | 2026-11-03 |
| Q-089 | Does the Takeout shape check pass on a real export? | owner | developer | none | 2026-10-30 |
| Q-090 | Does a multi-gigabyte mailbox save, copy, pause, restart, and resume? | owner | developer | none | 2026-10-30 |
| Q-091 | What does a real server say for a full mailbox or a refused message? | owner | developer | none | 2026-10-30 |
| Q-092 | Does a real export hold messages with no Message-ID? | owner | developer | none | 2026-10-30 |
| Q-093 | Where does a real Takeout put Gmail's filters, and under what name? | owner | developer | none | 2026-10-30 |
| Q-094 | Are the SMTP servers right? | owner | developer | none | 2026-10-30 |
| Q-095 | Does Gmail over IMAP match the Takeout and leave Gmail unchanged? | owner | developer | GM-26 | 2026-10-30 |
| Q-096 | Is the forwarding steps' Gmail wording right? | owner | developer | none | 2026-10-30 |
| Q-099 | Should any wf check steps take paths, so a branch that does not touch them skips them? | owner | developer | none | 2026-11-13 |
| Q-114 | Downlink's mark form and ID reply buttons scroll into view at an 800px window, not pinned like other step feet. Pin them too, or is scrolling enough? | designer | developer | DR-10 | 2026-11-14 |
| Q-115 | Which screen faults, Reach fixes, and frame updates from the 2026-11-15 deep screen review go in a screen-fix chunk, and how do screen runs get a keychain? | designer | developer | none | 2026-11-15 |
| Q-120 | Once Gmail is connected over IMAP, should Bring in your mail offer a Takeout box for contacts and calendars, as the app does, or the frame's After this step note? | designer | developer | GM-01, GM-26 | 2026-11-15 |
| Q-124 | Downlink's overview: the About text names the four rights in the frame and not the app, and the app gives every block row the tallest row's height. Which? | designer | developer | DR-01 | 2026-11-15 |
| Q-125 | Adding a company: should a bad email's example line use the company's own domain (privacy@pikeforms.test), as the frame does, or a fixed privacy@company.example? | designer | developer | DR-04 | 2026-11-15 |
| Q-126 | With Prepare's help hidden, should an About this step link stay above Country, as the app shows, or nothing, as the frame does? | designer | developer | DR-02 | 2026-11-15 |
| Q-127 | On Ask: should Export show before any request is made, and the pill read the law rather than Not started, as dr-requests-ask draws? | designer | developer | DR-06 | 2026-11-15 |
| Q-128 | Request steps: due-date colour, date field width, a faint Use the template with Save the letter, and the help and status words differ from the frames. Which way for each? | designer | developer | DR-07, DR-08, DR-10, DR-13 | 2026-11-15 |
| Q-131 | Why does Downlink's What came block vanish beside the assistant, and why is the narrow catalog's detail drawn over its list? | developer | developer | DR-10, APP-03 | 2026-11-15 |

- **Q-047.** The lines are draft copy in `plugins/uplink/data/providers.toml`. The free tiers and custom domains were rechecked on 2026-10-28; these two lines were not. From chunk 7.
  - Revisit when: Ken starts the real-provider and real-Takeout checks (D-WF-011), or a chunk prepares Uplink's first public release.
- **Q-048.** A domain with accented or non-Latin letters is refused for now. Accepting it needs the `idna` crate, a new dependency. From chunk 13.
  - Revisit when: a user reports a non-Latin domain, or a chunk touches the domain check.
- **Q-049.** DS-APP-12 Base is built in `tools/testdata` and used through the plugin's `*_with` calls. The app always shows the shipped list. `setup-guide-missing` asserts only that the parser refuses it, until a story decides what the step shows. The other DS-APP-12 snapshots are in Q-074. From chunk 13.
  - Revisit when: a chunk touches the setup step or the DS-APP-12 snapshots.
- **Q-050.** The per-provider line under "create the account" in `data/providers.toml` was written from memory on 2026-10-29. Check each against the provider's signup page. From chunk 13.
  - Revisit when: Ken starts the real-provider and real-Takeout checks (D-WF-011), or a chunk prepares Uplink's first public release.
- **Q-051.** The Mailfence site blocked the check on 2026-10-29, so its setup button opens the home page. Confirm the signup address and set `signup` in `data/providers.toml`. From chunk 13.
  - Revisit when: Ken starts the real-provider and real-Takeout checks (D-WF-011), or a chunk prepares Uplink's first public release.
- **Q-052.** The frames name Proton's import page, contacts, and calendar in general terms. The exact pages, and whether each takes an mbox, a vCard, and an iCal file, are checked against Proton's and Tuta's help before the step text and links ship.
  - The step buttons open each provider's app (`mail_import`, `contacts_import`, `calendar_import` in `data/providers.toml`), not a checked import page. From chunks 14 and 14b.
  - Revisit when: Ken starts the real-provider and real-Takeout checks (D-WF-011), or a chunk prepares Uplink's first public release.
- **Q-053.** `imap_host` and `app_password_page` in `data/providers.toml` were written from memory on 2026-10-30. Check each against the provider's help, which plans allow IMAP, and each plan's IMAP and SMTP limits. From chunks 14 and 14b.
  - Revisit when: Ken starts the real-provider and real-Takeout checks (D-WF-011), or a chunk prepares Uplink's first public release.
- **Q-054.** The folder rule was decided on 2026-10-30 (D-GM-027), and DS-GM-05 states it. Spam is exercised by the Gmail mailbox and the mail reader's tests.
  - The Takeout generator's mail still has only Inbox and four user labels, so a move from a Takeout does not exercise Spam, Trash, or the flags. The next refresh that touches GM-07 can bring it in line.
  - Revisit when: the next test-data refresh that touches GM-07.
- **Q-055.** A restore or a move finishes on the next launch, and the old process may still hold its database files for a moment. Linux does not mind. On Windows a rename of an open file fails, so this needs a real run there. From chunk 19.
  - Revisit when: a Windows machine is available, or a chunk prepares the first published release.
- **Q-056.** 19b replaced a stand-in file through the updater, with a signed payload. `v0.1.0-rc.1` (2026-11-03) is the first signed pair of real installers, as a draft pre-release. An update between two real AppImages, and its restart, wait for a second version and the host (Q-042), as does the Windows installer path.
  - Revisit when: a second signed version exists and the update host is chosen (Q-042).
- **Q-057.** Chunk 19f renamed the identifier to `org.freeorbit.desktop` (2026-11-03). It names the data folder and the updater's target, so it stays fixed from the first published release. `v0.1.0-rc.1` was built as Dealphabet, and an install of it keeps its data in the old folder, which the renamed app does not read.
  - Revisit when: a chunk prepares the first published release.
- **Q-058.** The setup is cross-built and never run on Windows by CI. It needs a real Windows run before the first published release.
  - Revisit when: a Windows machine is available, or a chunk prepares the first published release.
- **Q-059.** When the first collaborator joins: changes through pull requests with a review and a required check run, and release tags limited to maintainers.
  - Revisit when: the first collaborator joins.
- **Q-060.** The Linux build ran here on the processor, since the VM's card is too small. From chunk 20.
  - Revisit when: a Windows machine or a capable graphics card is available, or a chunk changes the runner.
- **Q-061.** A full disk stops a download with a plain save error. The app does not check the space first.
  - Revisit when: a chunk touches the model download, or a user hits a full disk.
- **Q-062.** The runner is answered (an Ollama already on the computer, or a downloaded llama.cpp server). Bringing your own model file depends on which formats the runner is set up for.
  - Revisit when: bring-your-own-model is designed, or the runner changes.
- **Q-063.** Chunk 20d shows only what a pressed control adds (D-ST-045). Checklist-wide questions and message contents stay undecided.
  - Revisit when: a story needs checklist-wide questions or message contents.
- **Q-064.** Chunk 20d ran against a stub model. How well a real model compares, explains, and keeps both addresses in a draft is not tested.
  - Revisit when: a chunk tests against a real model, or changes the assistant's prompts.
- **Q-065.** Run with `llama3.2` on Ollama 0.40.11 on 2026-11-02 and 2026-11-03. Ollama takes `response_format`, and with both tools 2 of 3 runs gave a proposal. The model cited no source, and one reply could not be read.
  - The llama.cpp runner is not tested, and it and Ollama have no retry without JSON mode. A cloud service does, after a 400.
  - Revisit when: a chunk tests against a real model, or changes the assistant's prompts, or the llama.cpp runner is first run for real.
- **Q-066.** The app never installs or starts a tool server, so this does not hold chunk 25. Our own test server is not something to ship or recommend. Pick one when user docs first say what to run. mcp-searxng is the tested candidate:
  - Tested on 2026-11-03: `isokoliuk/mcp-searxng:2.9.0` over `searxng/searxng:2026.11.1-10db664f1`, in one pod on 127.0.0.1, with JSON turned on in SearXNG. The app connected and found 4 tools.
  - Read a web page matched `web_url_read` by itself. Search the web asked for a pick, as `searxng_search_suggestions` also says search, and worked once `searxng_web_search` was chosen.
  - Searches for Spotify, PayPal, LinkedIn, and Amazon put the service's own help page first. Three of the four replies had a Google thumbnail among their first 3 addresses, and the server cannot leave thumbnails out.
  - In the app, Find on Spotify with `llama3.2` gave a proposal in about 10 seconds, citing the help page but holding one step of several. The app now passes over picture and video addresses (D-GM-062). Run again, three Finds gave an unreadable reply, one step, and 7 steps close to the help page.
  - So the server works for chunk 25, and the guide's quality still depends on the model.
  - Revisit when: user docs first say which tool server to run.
- **Q-067.** Not designed (2026-11-02). A plugin uses one model until the user changes it. It waits for a real need.
  - Revisit when: a plugin needs a second model.
- **Q-068.** For correction: no sign-in token for the tool server. When the tool fails, the panel says so and no model is asked. A reply that cannot be read as a proposal shows an error line and no Save. A proposal stays through closing the panel and ends when the user leaves the row, like its topic.
  - Revisit when: a chunk touches the correction panel or the tool panel.
- **Q-069.** Paused by Ken on 2026-11-08: one eval exists, and nothing runs it. Turning them back on means choosing when they run: by hand before a kit release, or in CI with an Anthropic API key and a budget per run.
  - Revisit when: a second kit eval is written, or before a kit release.
- **Q-070.** The Catalog shows Leave Google Drive and Leave Google Photos under "Coming later" as a placeholder (UI-012), and [next-plugin.md](../research/next-plugin.md) compares the candidates. They stay until a plugin's Step 1 picks one, or the list changes.
  - Revisit when: Downlink's last chunk is done, or a new plugin's Step 1 starts.
- **Q-071.** The placement check on 2026-11-07 found content faults the move kept as written, for the next refresh of each plugin:
  - Downlink `records.md` DS-GM-13 names a DS-DR-18 reply canary, which is D16's; `ask.md` DS-APP-6 gives `p-uk` the address `core.md` gives `p-eu`.
  - Downlink `wait.md` DS-APP-12 leans on a four-block table no test-data file holds, and "law row" wording reads like table talk.
  - Uplink `forwarding.md` names GreenMail and its command, which a blind spec should not.
  - Revisit when: the next test-data refresh of Downlink or Uplink.
- **Q-072.** Chunk 33 rewords only the request letter (DR-20, D-DR-001). The reminder, complaint, and ID reply each have their own required lines, and wait for a real need.
  - Revisit when: a user or reviewer needs to reword the reminder, complaint, or ID reply.
- **Q-073.** `app-settings-tool-empty` and `app-settings-ai-none` open Settings at the top, where their frames show the Assistant group. The Reach needs a step that scrolls to it. Found 2026-11-06.
  - Revisit when: a chunk touches Settings' Reaches, or screens --gate lists those two frames.
- **Q-074.** On 2026-11-03, 87 edge-case fixtures the Gmail spec names were not in the generator or its fixtures. Every profile and journey state is built. That is a match by name, so some cases may be tested under other names.
  - They include `own-link-address`, `own-save-blanks`, `own-save-nothing-left`, `own-cancel`, and `update-note-cancel` for GM-31. The DS-APP-12 Many and Single snapshots are unbuilt too. No chunk holds any of this, and Ken decides what to build.
  - Revisit when: a chunk touches GM-31 or the Gmail generator.
- **Q-075.** What "mature enough to open source" means (D-APP-007), and which license. How a community plugin is reviewed, signed, revoked, and sandboxed (the plugin API is the boundary a sandboxed format replaces). Whether a community plugin can ship its own assistant tools, and how they are constrained. APP-28 is the story, and the channel rules are in [decisions](decisions/).
  - Revisit when: open sourcing is planned, or a chunk takes up APP-28.
- **Q-076.** A catalog of service guides others contribute, with some review before a link is shown. It depends on Q-075 and a trust decision.
  - Revisit when: Q-075 is resolved.
- **Q-077.** An explicit send of only the service name and the guide the user wrote waits until there is somewhere to review it. Until then GM-31 keeps the user's guide on this machine.
  - Revisit when: Q-076 is resolved, or a chunk touches GM-31's guide.
- **Q-078.** When it exists: file shape, where it is stored, how a bad file is refused, and whether one file holds both appearances. An imported theme uses the token names and adds no second way to style the app. APP-26 leaves it out. Chunk 36's community themes (D-DS-030) may cover it.
  - Revisit when: chunk 36 (community themes) starts.
- **Q-079.** The request, reminder, and complaint letters, and each law's deadline rule, need a careful reading against the law text and the regulators' guidance before they ship. The research is in [data-requests.md](../research/data-requests.md).
  - Revisit when: a chunk prepares Downlink's first public release.
- **Q-080.** The overview shows what is late when it opens (DR-01), but nothing tells the user while the app is closed. A calendar file per due date, a desktop notification from a background helper, or nothing more. A background helper is an app change, so it is Step 3 for the app.
  - Revisit when: the app's Step 3 reopens, or a background helper is designed.
- **Q-081.** Weekends move a due date to Monday, and holidays are not counted in the first pass (D-DR-029). The legal reading (Q-079) still confirms how they count it.
  - Revisit when: a chunk prepares Downlink's first public release.
- **Q-082.** It counts sender domains before the full scan, so it is not what GM-13 finds: 27 against 22 on the enumerated mailbox (2026-11-02). How wrong it may be waits until real archives measure it.
  - Revisit when: Ken starts the real-provider and real-Takeout checks (D-WF-011), or a chunk prepares Uplink's first public release.
- **Q-083.** Ken decided on 2026-10-30 to finish the remaining Gmail stories first and come back to the real-provider checks, Q-083 to Q-096 (D-WF-011). They need a real account at each provider and his own Takeout, so only he can run them. Everything passes on synthetic data and GreenMail today, so these stay unverified for real use until done.
  - Signup, then import the saved mail file, the vCard, and the iCal files. Check the signup page, the signup note, that the three import buttons open the right pages, and that Proton takes each file. Type its counts into the check.
  - Revisit when: Ken starts the real-provider and real-Takeout checks (D-WF-011), or a chunk prepares Uplink's first public release.
- **Q-084.** The same as Q-083, plus whether Tuta imports an mbox at all, and on which plan.
  - Revisit when: Ken starts the real-provider and real-Takeout checks (D-WF-011), or a chunk prepares Uplink's first public release.
- **Q-085.** Signup, an app password, connect, copy, count. Check `imap_host`, the app-password page, where Sent, Archive, Junk, and Trash land, and that counts match after a copy and after a retry.
  - Revisit when: Ken starts the real-provider and real-Takeout checks (D-WF-011), or a chunk prepares Uplink's first public release.
- **Q-086.** The same as Q-085, plus which region's server a new account gets, whether the free plan allows IMAP, and the app-password page.
  - Revisit when: Ken starts the real-provider and real-Takeout checks (D-WF-011), or a chunk prepares Uplink's first public release.
- **Q-087.** The same as Q-085, plus the signup page (blocked on 2026-10-29, Q-051), whether IMAP needs a paid plan, and whether it uses app passwords.
  - Revisit when: Ken starts the real-provider and real-Takeout checks (D-WF-011), or a chunk prepares Uplink's first public release.
- **Q-088.** Run `scan` on a real export (chunk 22) and tick services. The scan and grouping are so far tested on generated archives.
  - Revisit when: Ken starts the real-provider and real-Takeout checks (D-WF-011), or a chunk prepares Uplink's first public release.
- **Q-089.** Run the shape check (Q-010) on a real export (chunk 8). It confirms the folder layout, the label names, and that Spam, Trash, and the Category labels follow the folder rules.
  - Revisit when: Ken starts the real-provider and real-Takeout checks (D-WF-011), or a chunk prepares Uplink's first public release.
- **Q-090.** Save the mail file and copy over IMAP from a multi-gigabyte archive, with a pause, a restart, and a resume.
  - Revisit when: Ken starts the real-provider and real-Takeout checks (D-WF-011), or a chunk prepares Uplink's first public release.
- **Q-091.** Faults GreenMail cannot make: a full mailbox, and a message the provider turns away, to see the real server's wording.
  - Revisit when: Ken starts the real-provider and real-Takeout checks (D-WF-011), or a chunk prepares Uplink's first public release.
- **Q-092.** A retry could copy those twice.
  - Revisit when: Ken starts the real-provider and real-Takeout checks (D-WF-011), or a chunk prepares Uplink's first public release.
- **Q-093.** The generator uses `Takeout/Mail/User Settings/Filters.xml`, and the reader accepts any XML under `Mail` with "filter" in its name.
  - Revisit when: Ken starts the real-provider and real-Takeout checks (D-WF-011), or a chunk prepares Uplink's first public release.
- **Q-094.** `smtp_host` in `data/providers.toml` (on port 465) was written from memory on 2026-10-30, and the tab cannot change it yet. Check each against the provider's help.
  - Revisit when: Ken starts the real-provider and real-Takeout checks (D-WF-011), or a chunk prepares Uplink's first public release.
- **Q-095.** Sign in to real Gmail with an app password. Check that the special-use folders come back as Sent, Spam, Trash, Drafts, Starred, and Important, that a message in several labels is one message, that the counts match the Takeout's, and that nothing in Gmail is marked read or moved. Gmail's `X-GM-LABELS` is not used; the folders are.
  - Revisit when: Ken starts the real-provider and real-Takeout checks (D-WF-011), or a chunk prepares Uplink's first public release.
- **Q-096.** The forwarding steps name Gmail's settings and options (Forwarding and POP/IMAP, "keep Gmail's copy in the Inbox", "delete Gmail's copy", "Disable forwarding") from memory. Check them in Gmail.
  - Revisit when: Ken starts the real-provider and real-Takeout checks (D-WF-011), or a chunk prepares Uplink's first public release.
- **Q-099.** Revisit when: when wf check feels slow on a docs-only or UI-only branch; time each step with wf check --all first
- **Q-114.** Revisit when: the next chunk that changes the Wait step
- **Q-115.** The flags and their kinds are in [screen-review-2026-11-15.md](../research/screen-review-2026-11-15.md). Ken chose a chunk of its own over fixing them in 38j, 2026-11-15. It ends by accepting a deep run.
- **Q-120.** Revisit when: the next chunk that changes Prepare's Bring in your mail step
- **Q-124.** Revisit when: the next chunk that changes Downlink's overview or the ui-kit's BlockGrid
- **Q-125.** Revisit when: the next chunk that changes Downlink's Add a company form
- **Q-126.** Revisit when: the next chunk that changes Downlink's Prepare step
- **Q-127.** Revisit when: the next chunk that changes Downlink's Ask step or Requests toolbar
- **Q-128.** Revisit when: the next chunk that changes Downlink's request steps
- **Q-120.** gm-prepare-imap-connected. GM-26.5 says contacts and calendars need a Takeout archive, and GM-01.12 that a Takeout then adds only contacts, calendars, and filters: the app's box offers just that. Lean: the app.
- **Q-124.** dr-overview-start, dr-overview. DR-01.7 asks the help to say what each block holds, that the plugin never sends anything, and that data stays here: the app's text says all three. The frame adds the four rights. Row height comes from the shared BlockGrid, so it reaches Uplink's overview too.
- **Q-125.** dr-prepare-add. DR-04.2 asks only that a bad email says what is wrong under the field, which both do. The red border was a fault, fixed in 38p.
- **Q-126.** dr-prepare-not-covered. No line names the link; it is how StepHelp brings hidden help back everywhere.
- **Q-127.** dr-requests-ask. DR-06.2 and DR-06.5 are met by the app: a line each of what a choice gets and does not, and the help names each article. Export before a request has nothing to export.
- **Q-128.** dr-requests-letter-moved, -dates, -complaint, -answered, -extended, -id-reply, -reminder. DR-07.4 asks for "Use the template", which the app shows faint while the letter is the template. DR-01.3 makes answered in part past its due date late, so "Late 14 days" fits. The rest is colour, width, and wording.
- **Q-131.** Faults the 38p deep run found and 38p left open. On downlink-ai-on-no-model and the request steps beside the assistant (dr-requests-reply-ai, -rights-ai, -complaint, downlink-rec-remove-canaries), What came and its "things missing" box are gone, not squeezed: a flex-shrink fix changed nothing. On app-catalog and its family at narrow width, the detail is drawn over the list, so Downlink is cut and Coming later hidden. Read the DOM with the app-testing skill before changing CSS.
- **Q-131.** Revisit when: the next chunk that changes Downlink's Wait step or the catalog page
