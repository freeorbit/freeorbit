# Resolved questions

Questions from [open-questions.md](open-questions.md) that are settled, oldest first, with the date. Kept so the reason behind a chunk is not lost. The decision itself is in [decisions](decisions/). Search it for a Q-ID, a topic, or a date, and never read it in full.

| ID | Question | Needs | From | Story | Raised | Resolved | Decision |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Q-001 | What are the tech stack and data for Step 3? | developer | developer | none | 2026-10-27 | 2026-10-27 | D-ST-001, D-ST-002, D-ST-004, D-ST-005, D-ST-007 |
| Q-002 | What does the app collect, and what goes in a backup? | owner | developer | none | 2026-10-27 | 2026-10-27 | D-APP-008, D-ST-005 |
| Q-003 | How does the plugin reach Gmail? | owner | developer | none | 2026-10-27 | 2026-10-27 | D-GM-001 |
| Q-004 | How does the plugin write to the new provider? | owner | developer | none | 2026-10-27 | 2026-10-27 | D-GM-002 |
| Q-005 | Where do the service guides come from? | owner | developer | APP-05 | 2026-10-27 | 2026-10-28 | D-GM-005 |
| Q-006 | How do the stories word the Takeout archive? | owner | developer | GM-01, GM-02, GM-21 | 2026-10-28 | 2026-10-28 | D-GM-004 |
| Q-007 | How are appearance and accent stored (chunk 6)? | developer | developer | APP-22 | 2026-10-30 | 2026-10-30 | none: rows in the settings table, applied by swapping the variables in tokens.css |
| Q-008 | Should the plugin change the email on each service for the user? | owner | developer | none | 2026-10-30 | 2026-10-30 | none: no, the user follows the guide and the plugin records the status |
| Q-009 | How long does monitoring run, and how is the Gmail mailbox deleted? | owner | developer | GM-21 | 2026-10-30 | 2026-10-30 | none: at launch and while open, and deletion through Google's own page |
| Q-010 | How is the real Takeout's shape checked? | developer | developer | none | 2026-10-28 | 2026-10-28 | none: a script Ken runs on his own export, printing no header value |
| Q-011 | What stands in for the new mailbox and the keychain in tests (chunk 14b)? | developer | developer | none | 2026-10-30 | 2026-10-30 | D-GM-030 |
| Q-012 | Is an own domain allowed with advanced mode off? | owner | developer | GM-24 | 2026-10-29 | 2026-10-29 | D-GM-022 |
| Q-013 | What does the advanced mode sentence say (chunk 6)? | designer | developer | APP-19 | 2026-10-30 | 2026-10-30 | D-DS-017 |
| Q-014 | How is the plugin overview grouped? | designer | developer | none | 2026-10-30 | 2026-10-30 | none: four blocks, Prepare, Move, Accounts, and Finish |
| Q-015 | Which accent and reference apps do the frames use, and what is the appearance scope? | designer | developer | APP-26 | 2026-10-30 | 2026-10-30 | D-DS-012, D-DS-014 |
| Q-016 | How does the scan find services, and can the user add one by name? | owner | developer | GM-13, GM-32 | 2026-10-28 | 2026-10-29 | D-GM-007, D-GM-013 |
| Q-017 | How does each Accounts step explain itself? | designer | developer | APP-23, GM-13 | 2026-10-28 | 2026-10-28 | D-GM-006, D-DS-008 |
| Q-018 | Is the categorization and guides wording accepted? | owner | developer | GM-14 | 2026-10-29 | 2026-10-29 | D-GM-008 |
| Q-019 | How does the user reorder services and change a category? | designer | developer | GM-14, GM-15 | 2026-10-29 | 2026-10-29 | D-GM-012 |
| Q-020 | What do chunk 11's added service and its frames look like? | designer | developer | GM-27, GM-32 | 2026-10-29 | 2026-10-29 | D-GM-013, D-GM-014 |
| Q-021 | How is chunk 12's guide drift settled? | designer | developer | none | 2026-10-29 | 2026-10-29 | D-GM-017, D-GM-018 |
| Q-022 | What does chunk 13's setup save, and are its frames drawn first? | owner | developer | none | 2026-10-29 | 2026-10-29 | D-GM-020, D-GM-024 |
| Q-023 | How is chunk 14 split, and what does its check show? | owner | developer | none | 2026-10-29 | 2026-10-30 | D-GM-025, D-GM-026 |
| Q-024 | With Ollama, does the app or the model call the tool? | developer | developer | none | 2026-11-01 | 2026-11-01 | D-APP-026 |
| Q-025 | Does the app offer every choice chunk 21's settings frames show? | designer | developer | APP-26 | 2026-11-02 | 2026-11-02 | D-DS-016 |
| Q-026 | Is chunk 7 done, given gm-prepare's differences from the app? | owner | developer | none | 2026-10-28 | 2026-11-02 | D-GM-053 |
| Q-027 | Is the Gmail test-data spec accepted? | owner | developer | none | 2026-11-02 | 2026-11-02 | D-GM-053 |
| Q-028 | Which security tools does the project add? | owner | developer | none | 2026-11-02 | 2026-11-02 | D-WF-021 |
| Q-029 | Are the Sage, Violet, and Amber accent values accepted? | designer | developer | none | 2026-10-30 | 2026-11-03 | D-DS-019 |
| Q-030 | Should Appearance offer Match this computer? | owner | developer | none | 2026-10-30 | 2026-11-03 | D-DS-020 |
| Q-031 | Are chunk 25's tools-per-plugin stories, frames, and defaults accepted? | owner | developer | none | 2026-11-03 | 2026-11-03 | D-APP-027 |
| Q-032 | How are chunk 26's four hand-over frame drifts settled? | designer | developer | APP-37 | 2026-11-06 | 2026-11-06 | D-APP-028, D-APP-029 |
| Q-033 | How are chunk 26's frame checks settled? | designer | developer | APP-37 | 2026-11-06 | 2026-11-06 | D-APP-028, D-APP-029 |
| Q-034 | Are the release build's downloads pinned and checked? | developer | developer | none | 2026-11-03 | 2026-11-03 | D-ST-086, D-ST-085 |
| Q-035 | Do release builds fit the free plan's Actions minutes? | owner | developer | none | 2026-11-03 | 2026-11-03 | none: a release costs under 30 of 2,000 minutes a month, so nothing moves off CI |
| Q-036 | What does the AppImage do on a Linux older than glibc 2.39? | owner | developer | none | 2026-11-03 | 2026-11-03 | D-APP-023 |
| Q-037 | Do guide proposals hold up on real page text? | developer | developer | GM-29 | 2026-11-03 | 2026-11-03 | D-GM-063 |
| Q-038 | When does the full deep security review run? | reviewer | owner | none | 2026-11-06 | 2026-11-08 | none: chunk 36b ran it on 2026-11-08 with every scanner and both fuzzers |
| Q-039 | What are the app, its identifier, the repo, and the plugins called? | owner | developer | none | 2026-11-02 | 2026-11-04 | D-APP-012, D-APP-013, D-APP-019, D-GM-061, D-DR-010 |
| Q-040 | How does a date field show and take dates? | designer | developer | none | 2026-11-05 | 2026-11-08 | D-DS-029 |
| Q-041 | Does gm-accounts-added's Reach open the add field? | developer | developer | GM-32 | 2026-11-06 | 2026-11-08 | none: the Reach now opens Add a service and types Harbor Pottery (#67) |
| Q-097 | Should Rust crate folders match their package names, such as crates/freeorbit-core, as matklad advises? | owner | developer | none | 2026-11-11 | 2026-11-11 | D-APP-037 |
| Q-098 | Should tools/testdata keep its name and place, given it holds the test harness and plugin integration tests, not a repo tool? | owner | developer | none | 2026-11-11 | 2026-11-12 | D-APP-039 |
| Q-100 | How does a Guides run call Claude: batch size, prompt, retries, and the cost estimate? | developer | designer | GM-37 | 2026-11-13 | 2026-11-13 | D-GM-071, D-APP-042 |
| Q-101 | Does Check existing also use source-page changes, when the app fetches no web pages itself (D-ST-018)? | owner | developer | GM-39 | 2026-11-13 | 2026-11-13 | D-GM-076 |
| Q-102 | How does a developer build find the repo copy and write a service file, and what marks a build as developer? | developer | developer | GM-41 | 2026-11-13 | 2026-11-13 | D-GM-074 |
| Q-103 | What happens to the catalog tool's other jobs: placing Unsorted services with Haiku, scanning for candidates, and the `catalog-state.toml` file? | owner | developer | GM-41 | 2026-11-13 | 2026-11-13 | D-GM-076 |
| Q-104 | What does the threat model add for Claude choosing its own pages: a page that plants a link or a step? | reviewer | developer | APP-44 | 2026-11-13 | 2026-11-13 | none: the threat model now has the web task's boundaries and two known gaps |
| Q-108 | Downlink scenarios install only Downlink, so Uplink is absent from the sidebar where every Downlink frame draws it. Install Uplink in the scenarios, or redraw the sidebar? | designer | developer | DR-01 | 2026-11-14 | 2026-11-14 | D-DR-056 |
| Q-109 | Downlink request panels are cut off at the 800px window's foot on eleven screens. Should the panel scroll, or the frames show the cut? | designer | developer | DR-07 | 2026-11-14 | 2026-11-14 | D-DR-056 |
| Q-110 | A picked, unsaved country reads Not started where frames say In progress; Prepare reads In progress where the overview frame says Done. Which wording is right? | designer | developer | DR-01 | 2026-11-14 | 2026-11-14 | D-DR-057 |
| Q-111 | Downlink's fixed copy differs from its frames on several screens, such as the deadline weekend sentence and the Germany state hint. Redraw the frames or change the copy? | designer | developer | DR-02 | 2026-11-14 | 2026-11-14 | D-DR-057 |
| Q-112 | The app adds pieces the frames lack: a method choice and Back in Send, Save the letter, and name fields above Reword's letter. Redraw the frames to match? | designer | developer | DR-08 | 2026-11-14 | 2026-11-14 | D-DR-057 |
| Q-105 | Should the scan merge a service's catalog domains, such as facebookmail.com and facebook.com, into one row? | owner | developer | GM-13 | 2026-11-13 | 2026-11-15 | D-GM-105 |
| Q-116 | Move's header pill reads Checked once the copy is checked, while Forward and Filters are still open; the frames keep In progress. Which? | designer | developer | GM-10, GM-11 | 2026-11-15 | 2026-11-15 | D-GM-107 |
| Q-117 | On the connect form, should Allow and connect be dimmed with no password, name the provider in a refused line, and bold the sample password, as the frames do? | designer | developer | GM-07, GM-26 | 2026-11-15 | 2026-11-15 | D-GM-107 |
| Q-119 | gm-overview-waiting asks for Google's forwarding code in the app; GM-11 says the app never reads it. Redraw the frame to the app's Move block? | designer | developer | GM-11, GM-18 | 2026-11-15 | 2026-11-15 | D-GM-107 |
| Q-118 | Should Move's folder table be one bordered table with status icons, and the copy box give a time estimate, as gm-move and gm-move-imap-ready draw? | designer | developer | GM-07 | 2026-11-15 | 2026-11-15 | D-GM-107 |
| Q-107 | gm-accounts-tell-draft shows Connect to your new mailbox first and 0 picked on gmail-ask-notify, where the frame has 12 picked: which state should it start from? | designer | developer | GM-30 | 2026-11-13 | 2026-11-15 | D-GM-112 |
| Q-121 | Should Retire's strip start with the final Takeout backup's date, as gm-finish draws, before the count still to do? | designer | developer | GM-22, GM-23 | 2026-11-15 | 2026-11-15 | D-GM-113 |
| Q-123 | The assistant's look: suggested prompts under a reply, the footer and topic words, the replace-guide note's size, and the question as a bubble. Redraw the frames to the app? | designer | developer | GM-05, GM-29, APP-29 | 2026-11-15 | 2026-11-15 | D-GM-111 |
| Q-130 | Should the checklist head follow the frame: a Reorder arrows icon, Suggested first on the first group, and Add a service under the last group? | designer | developer | GM-15, GM-18, GM-34, APP-37 | 2026-11-15 | 2026-11-15 | D-GM-109 |
| Q-122 | The open service's guide: the Edit pencil, where the no-guide explainer sits, Edit guide on a task no source covers, and a help-page button. Which way for each? | designer | developer | GM-16, GM-31, GM-34 | 2026-11-15 | 2026-11-15 | D-GM-116 |
| Q-061 | Should the app check disk space before a model download? | owner | developer | none | 2026-10-31 | 2026-11-15 | D-APP-061 |
| Q-133 | Should Tell's Send and Finish buttons share one row, and the guided steps fit at 1280x800, as the frames draw them? | designer | developer | GM-20 | 2026-11-15 | 2026-11-15 | none: Finish sits beside Send in every Tell state, as the frames draw it; 38q |
| Q-106 | With the assistant panel open on a scanned service, should the detail pane scroll or reflow, so No guide yet and the status buttons are not cut off? | designer | developer | GM-29 | 2026-11-13 | 2026-11-15 | D-DS-038 |
| Q-115 | Which screen faults, Reach fixes, and frame updates from the 2026-11-15 deep screen review go in a screen-fix chunk, and how do screen runs get a keychain? | designer | developer | none | 2026-11-15 | 2026-11-15 | D-APP-063, D-DR-063, D-DR-064, D-GM-118, D-DS-038 |
| Q-073 | How does the Settings Reach scroll to the Assistant group? | developer | developer | none | 2026-11-06 | 2026-11-15 | none: the show Assistant run step scrolls to the group, as the deep run pictured; Ken, 38i2 start, 2026-11-15 |
| Q-136 | How deep does the merge to one dataset per flow area go: docs only, keeping the old IDs as named parts, or a renumber through the generator, fixtures, and markers? | owner | developer | none | 2026-11-16 | 2026-11-16 | D-WF-102 |
| Q-067 | Should one plugin use a local model for one control and a cloud one for another? | owner | owner | none | 2026-11-02 | 2026-11-16 | D-APP-071 |
| Q-129 | Settings' Assistant: Where it runs as plain text when there is one place, and the Updates, Appearance, and Cloud service sections the frames do not draw. Redraw the frames? | designer | developer | APP-12, APP-13, APP-17 | 2026-11-15 | 2026-11-16 | D-APP-072 |
| Q-074 | Which of the 87 unbuilt Gmail edge fixtures get built? | owner | developer | GM-31 | 2026-11-02 | 2026-11-16 | D-APP-073 |
| Q-113 | What is the largest cap the Guides run field takes, and is a cap past it, or below a cent such as 0.001, refused or rounded? | owner | developer | GM-37 | 2026-11-14 | 2026-11-16 | D-GM-120 |
| Q-088 | Does the catalog tool's scan work on a real Takeout? | owner | developer | none | 2026-11-03 | 2026-11-17 | D-GM-134 |
| Q-137 | 28 screens left open by 37a's deep run differ from their frames or show faults. Which are fixes, and which drift does the designer accept? | designer | developer | none | 2026-11-16 | 2026-11-19 | D-DS-039, D-DS-040, D-GM-141 |
| Q-132 | Should Move's folder table be one bordered table with status icons, as gm-move draws, or keep the app's separate rows? | designer | developer | GM-07 | 2026-11-15 | 2026-11-23 | D-DS-133 |
| Q-099 | Should any wf check steps take paths, so a branch that does not touch them skips them? | owner | developer | none | 2026-11-13 | 2026-11-23 | D-DS-134 |
| Q-142 | Retry: does it send only to the people it failed for, as its help says, or to everyone still to tell, as it does? | designer | developer | GM-20 | 2026-11-23 | 2026-11-24 | D-GM-180 |
| Q-138 | app-settings and app-settings-custom show the data folder as plain text and Check now off. Redraw the frames, or wait for 19j? | designer | developer | APP-18, APP-20 | 2026-11-19 | 2026-11-25 | D-APP-093 |

- **Q-001.** Answered in [architecture.md](../app/architecture.md): Tauri 2, Rust, React with TypeScript; built-in plugins behind the plugin API with a manifest the user approves; SQLite per plugin; an encrypted backup archive; the Tauri updater with signed releases.
- **Q-002.** No telemetry and no opt-in crash reports. A backup holds settings and plugin data, encrypted with a passphrase the app does not keep, and never credentials.
- **Q-003.** A Takeout archive on the everyday path, IMAP with an app password in advanced mode, no Gmail API.
- **Q-004.** IMAP where the provider allows it, the provider's importer for Proton, Tuta, and plans without IMAP, and vCard and iCal files for contacts and calendars.
- **Q-005.** A small catalog ships with the plugin and updates with it (APP-05). An unknown service shows an honest gap and can still be marked.
- **Q-006.** GM-01 is bringing in a Takeout archive, GM-25 is merged into it, and GM-02 and GM-21 say the archive is a snapshot.
- **Q-007.** `appearance` and `accent` are rows in the settings table and apply by swapping the variables in `tokens.css`. The Appearance group sits in Settings, with no light duplicate of the other frames.
- **Q-008.** The default is no: the user follows the guide and the plugin records the status. Automating it would mean storing credentials or driving a browser on banks and shops, a different product with a different risk. If it is ever in scope, it is opt-in per service.
- **Q-009.** Monitoring watches the new mailbox at launch and while the app is open, not as a background service, for as long as the user chooses. "Delete the mailbox" guides the user to Google's own page and calls no delete API.
- **Q-010.** A script Ken runs on his own export prints the layout, names, counts, header names, encodings, and line endings, never a header value. Running it is Q-089.
- **Q-011.** GreenMail in a Podman container, and any data folder other than the real one uses a separate keychain service name. GreenMail cannot fill a quota or turn away one message, so those paths are tested only through their messages.
- **Q-013.** The toggle is gone (APP-19), so the settings frames drop it in chunk 21.
- **Q-015.** The accent is blue on neutral Breeze greys, frames are checked against Dolphin and System Settings, and APP-26 scopes the later appearance choices.
- **Q-016.** GM-13 finds an organization from headers, and GM-32 adds a service by name. The scan was built in chunk 9, and adding by name in chunk 11, both on 2026-10-29. Ken accepted `gm-accounts-scan` on 2026-10-29.
- **Q-017.** GM-13, GM-14, GM-15, GM-16, GM-27, GM-28, GM-29, and GM-31 were revised, and the Accounts frames drawn and accepted. Step help then became an app piece (APP-23) used on every Gmail step. Ken accepted that wording and the redrawn overview, Prepare, Move, and Finish frames the same day.
- **Q-018.** Ken accepted the Step 1 wording on 2026-10-29, and the redrawn Accounts frames the same day. The architecture and the chunk 10, 11, 12, and 20 rows were brought in line, Ken accepted the test-data refresh's proposed rules, and chunks 10 and 11 were built, all the same day.
- **Q-019.** GM-14 and GM-15 let the user move a service and reorder, but no frame showed how. Ken chose a reorder mode from the list toolbar and a category menu from the "Change category" link, accepted `gm-accounts-reorder`, and chunk 10 was built to it.
- **Q-020.** Ken accepted the bordered groups, the add link, `gm-accounts-added`, and `gm-confirm-remove-service`. The other Accounts lists were redrawn to match. An added service shows "You added this. There is no mail behind it." where the scan facts go. The facts box and the guide for scanned services are chunk 12.
- **Q-021.** Steps in a section, a count on a collapsed section, View in place, the kinds on the facts line, the opener, and the storage and export choices. `gm-accounts-edit-guide` was drawn and accepted. Ken also chose a line under the user's own sections that says the guide is theirs, and `gm-accounts-own-guide` was redrawn with it.
- **Q-022.** Ken chose to draw the setup frames before building, and to save the guide and the address only. The password, the user-entered host approval, the fake mail server, and the keychain rule wait until chunk 14. `gm-prepare-setup`, `gm-prepare-setup-refused`, and `gm-prepare-own-domain` were redrawn and accepted.
- **Q-023.** The chunk-start check found that `gm-move` showed an IMAP copy to Proton, which the architecture guides to Proton's own import, and that the folder choice, the guided import, contacts, calendar, and the check had no frame. Ken split the chunk on 2026-10-29: 14 is the guided path and the check, with no new libraries, and 14b is the IMAP copy. The frames were accepted on 2026-10-30. For a provider the plugin cannot read, the user types the new-side count.
- **Q-024.** Checked at the 20e start: Ollama's [tool calling docs](https://docs.ollama.com/capabilities/tool-calling) show the client running the tool. So the app is the caller.
- **Q-025.** `app-settings` and `app-settings-custom` show APP-26, and the app offered every choice they show.
- **Q-026.** Ken moved chunk 7 to Done on 2026-11-02. `gm-prepare` still differs from the app: its help strip sits under the title, where the app follows the decision and puts it first, its rows have borders, and its button sits in a fixed footer.
- **Q-027.** Its Gaps section keeps what the stories do not say yet.
- **Q-028.** Ken added `gitleaks` and `cargo-fuzz`. The work is chunk 23.
- **Q-030.** Settings offers Light and Dark only.
- **Q-032.** The skipped row and the added row's domain in `dr-prepare-from-uplink`, the folded rows in `app-handover`, and the notice after Send.
- **Q-033.** The Send icon, the not-sent line, the companies page after a hand-over, and DS-APP-5's unit fixtures.
- **Q-034.** Closed by chunk 19h: the AppImage tools are checked against recorded hashes, and the Windows SDK and CRT are pinned. See [releasing.md](../workflow/releasing.md#build-tools).
- **Q-035.** The first test build, cold, took 28 minutes on 2026-11-03 (run 41605791856): 3 to build cargo-xwin, 13 for the AppImage, 11 for the Windows setup. A warm build, the `v0.1.0-rc.1` tag, took 7 minutes.
- **Q-036.** The AppImage needs glibc 2.39. On an older system it fails with a library error before any window opens. The README and release notes say it. A launcher check that shows a plain message could come later, as its own question.
- **Q-037.** Tested with a throwaway server of our own that searches DuckDuckGo and reads the top 3 pages, as chunk 25's steps would, with `llama3.2` on Ollama.
  - PayPal's guide matched PayPal's help page, its source passed the rules, and no link was marked. Spotify's steps were plausible, with no source. Amazon's came back as broken steps with stray JSON, and Save was still offered. LinkedIn had no answer after 22 seconds.
  - So the design holds, and the quality depends on the model and the pages. Chunk 25 refuses a reply with broken steps.
- **Q-038.** Ken chose a security pass only, with both fuzzers, on 2026-11-06, and stopped it before the scanners finished. Chunk 36b's full deep review at 42c017c covered it. See [the research](../research/security-review-coverage.md).
- **Q-039.** The app is Freeorbit, renamed in chunk 19f. The identifier is `org.freeorbit.desktop`, the repo is `freeorbit/freeorbit`, and Ken registered `freeorbit.org`. Chunk 19g named the plugins Uplink and Downlink. The naming ideas are in [naming.md](../research/naming.md#plugin-names).
- **Q-040.** Raised twice: Downlink's "Sent on" used the system date picker in the desktop's format (2026-11-05), and the send, mark, dates, and reminder steps showed `05/14/2026` against the frames' day first (2026-11-06, `dr-requests-mark` and others). D-DS-029 makes a date a ui-kit text field with our own calendar. No chunk row names building it yet.
