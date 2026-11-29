# Open questions

Every question the app and its plugins have not settled, in one table under the chunk it blocks, or under "Not tied to a chunk yet": design, product, test data, and things to check. Do not treat one as a decision. Add one with `npx wf question add`. When the role in Needs answers, the answer goes in [decisions](decisions/), and `npx wf question resolve` moves the row to [the resolved questions](questions-resolved.md) with the date. A chunk's row is in [build-order.md](build-order.md#chunks). Search for a Q-ID, a chunk number, or a word, and read only that section.

## 19j: Update host

| ID | Question | Needs | From | Story | Raised |
| --- | --- | --- | --- | --- | --- |
| Q-056 | Does an update work from one real AppImage to the next, and on Windows? | developer | developer | none | 2026-10-30 |

- **Q-056.** 19b replaced a stand-in file through the updater, with a signed payload. `v0.1.0-rc.1` (2026-11-03) is the first signed pair of real installers, as a draft pre-release. An update between two real AppImages, and its restart, wait for a second version and the host (Q-042), as does the Windows installer path. The plan (19j): once the repo is public and two final releases are out, install the older AppImage and Windows setup, check from Settings, and see each update to the newer one through freeorbit.org, restart, and keep its data; then again with freeorbit.org's `app/latest.json` unreachable, to prove the GitHub fallback.

## 36: Looks and themes

| ID | Question | Needs | From | Story | Raised |
| --- | --- | --- | --- | --- | --- |
| Q-044 | Where are community looks and themes hosted, and who reviews them? | owner | owner | none | 2026-11-08 |
| Q-046 | What file format does a look or theme use, and may a look name an icon set? | developer | owner | none | 2026-11-08 |
| Q-078 | How does theme import work? | designer | developer | APP-26 | 2026-10-30 |

- **Q-044.** Alongside the plugin catalog's open question (Q-075). Step 3.
- **Q-046.** Such as the W3C design tokens format or our own TOML. Step 3.
- **Q-078.** When it exists: file shape, where it is stored, how a bad file is refused, and whether one file holds both appearances. An imported theme uses the token names and adds no second way to style the app. APP-26 leaves it out. Chunk 36's community themes (D-DS-030) may cover it.

## CH-53: Go public

| ID | Question | Needs | From | Story | Raised |
| --- | --- | --- | --- | --- | --- |
| Q-075 | When is the app open sourced, under which license, and how are community plugins trusted? | owner | developer | APP-28 | 2026-10-30 |

- **Q-075.** What "mature enough to open source" means (D-APP-007), and which license. The licence is decided (D-APP-099); when to open source, and community plugin trust, stay open. How a community plugin is reviewed, signed, revoked, and sandboxed (the plugin API is the boundary a sandboxed format replaces). Whether a community plugin can ship its own assistant tools, and how they are constrained. APP-28 is the story, and the channel rules are in [decisions](decisions/). Ken's idea, 2026-11-28: community plugins are installed from a marketplace.

## Not tied to a chunk yet

| ID | Question | Needs | From | Story | Raised |
| --- | --- | --- | --- | --- | --- |
| Q-047 | Do the real-provider and real-Takeout checks pass (D-WF-011)? | owner | developer | none | 2026-10-30 |
| Q-049 | What does the setup step show when the provider snapshot is missing? | owner | developer | none | 2026-10-30 |
| Q-054 | When does the Takeout generator's mail get Spam, Trash, and the flags? | developer | developer | none | 2026-10-30 |
| Q-055 | Does a restore or a folder move finish on Windows? | developer | developer | APP-18, APP-21 | 2026-10-30 |
| Q-058 | Do a first install, an update, and the restart work on a real Windows? | developer | developer | none | 2026-11-03 |
| Q-059 | When is `main` protected, and with which rules? | owner | developer | none | 2026-11-03 |
| Q-060 | Does the assistant work in the Windows build and on a graphics card? | developer | developer | none | 2026-10-31 |
| Q-064 | How well does a real model compare, explain, and draft? | developer | developer | none | 2026-11-01 |
| Q-065 | Do real models and tools give proposals reliably? | developer | developer | none | 2026-11-01 |
| Q-070 | Which plugins come after Downlink? | owner | owner | none | 2026-11-08 |
| Q-076 | Should there be a community catalog of service guides? | owner | developer | none | 2026-10-30 |
| Q-077 | Where can a user send a found link for review? | owner | developer | GM-31 | 2026-10-30 |
| Q-079 | Are Downlink's letters and deadline rules right against the law? | owner | developer | none | 2026-11-04 |
| Q-080 | How does Downlink tell the user a deadline passed while the app is closed? | owner | developer | DR-01 | 2026-11-04 |
| Q-081 | How do the EU regulators and the ICO count the month? | owner | developer | none | 2026-11-04 |
| Q-131 | Why does Downlink's What came block vanish beside the assistant, and why is the narrow catalog's detail drawn over its list? | developer | developer | DR-10, APP-03 | 2026-11-15 |
| Q-144 | Two Requests detail panes cut their content at 1280x800: is each a fault to fix? | designer | developer | DR-11 | 2026-11-24 |
| Q-149 | Which of the 36 screens CH-44's deep run left out are settled by redrawing the frame, and which by fixing the app? | designer | developer | none | 2026-11-26 |
| Q-150 | Build DS-GM-40's GT21 (three services with only mail I wrote, one with the assistant's yes), moved out of CH-42 by D-GM-217? | developer | developer | GM-36, GM-42 | 2026-11-27 |
| Q-152 | How should a row leaving a list fade out, when plugin lists update from live data and nothing knows which row left? | developer | developer | APP-26 | 2026-11-29 |
| Q-153 | On Windows, should our own Maximize button open Snap Layouts, through a tauri-plugin-frame fork, a new library? | developer | owner | APP-39 | 2026-11-29 |
| Q-154 | On macOS, should the app's own title bar use Overlay with the traffic lights at the left, the sidebar's brand row stepping clear of them? | developer | owner | APP-39 | 2026-11-29 |




- **Q-047.** The checks only Ken can run, with a real account at each provider and his own Takeout (D-WF-011). Everything passes on synthetic data and GreenMail today, so these stay unverified for real use until done. Merged from 19 questions on 2026-11-27; each keeps its old ID here.
  - Q-047: Are the providers' privacy and encryption lines right? The lines are draft copy in `plugins/uplink/data/providers.toml`. The free tiers and custom domains were rechecked on 2026-10-28; these two lines were not. From chunk 7.
  - Q-050: Are the per-provider signup notes right? The per-provider line under "create the account" in `data/providers.toml` was written from memory on 2026-10-29. Check each against the provider's signup page. From chunk 13.
  - Q-051: What is Mailfence's signup page? The Mailfence site blocked the check on 2026-10-29, so its setup button opens the home page. Confirm the signup address and set `signup` in `data/providers.toml`. From chunk 13.
  - Q-052: Which Proton and Tuta pages take the mail, vCard, and iCal files? The frames name Proton's import page, contacts, and calendar in general terms. The exact pages, and whether each takes an mbox, a vCard, and an iCal file, are checked against Proton's and Tuta's help before the step text and links ship.
  - Q-053: Are the IMAP servers, app-password pages, and plan limits right? `imap_host` and `app_password_page` in `data/providers.toml` were written from memory on 2026-10-30. Check each against the provider's help, which plans allow IMAP, and each plan's IMAP and SMTP limits. From chunks 14 and 14b.
  - Q-082: How wrong may GM-02's estimate be? It counts sender domains before the full scan, so it is not what GM-13 finds: 27 against 22 on the enumerated mailbox (2026-11-02). How wrong it may be waits until real archives measure it.
  - Q-083: Proton Mail: do signup and the three imports work? Ken decided on 2026-10-30 to finish the remaining Gmail stories first and come back to the real-provider checks, Q-083 to Q-096 (D-WF-011). They need a real account at each provider and his own Takeout, so only he can run them. Everything passes on synthetic data and GreenMail today, so these stay unverified for real use until done.
  - Q-084: Tuta: do signup and the three imports work, and does it take an mbox? The same as Q-083, plus whether Tuta imports an mbox at all, and on which plan.
  - Q-085: Fastmail: do an app password, connect, copy, and count work? Signup, an app password, connect, copy, count. Check `imap_host`, the app-password page, where Sent, Archive, Junk, and Trash land, and that counts match after a copy and after a retry.
  - Q-086: Zoho Mail: do an app password, connect, copy, and count work? The same as Q-085, plus which region's server a new account gets, whether the free plan allows IMAP, and the app-password page.
  - Q-087: Mailfence: do signup, an app password, connect, copy, and count work? The same as Q-085, plus the signup page (blocked on 2026-10-29, Q-051), whether IMAP needs a paid plan, and whether it uses app passwords.
  - Q-089: Does the Takeout shape check pass on a real export? Run the shape check (Q-010) on a real export (chunk 8). It confirms the folder layout, the label names, and that Spam, Trash, and the Category labels follow the folder rules.
  - Q-090: Does a multi-gigabyte mailbox save, copy, pause, restart, and resume? Save the mail file and copy over IMAP from a multi-gigabyte archive, with a pause, a restart, and a resume.
  - Q-091: What does a real server say for a full mailbox or a refused message? Faults GreenMail cannot make: a full mailbox, and a message the provider turns away, to see the real server's wording.
  - Q-092: Does a real export hold messages with no Message-ID? A retry could copy those twice.
  - Q-093: Where does a real Takeout put Gmail's filters, and under what name? The generator uses `Takeout/Mail/User Settings/Filters.xml`, and the reader accepts any XML under `Mail` with "filter" in its name.
  - Q-094: Are the SMTP servers right? `smtp_host` in `data/providers.toml` (on port 465) was written from memory on 2026-10-30, and the tab cannot change it yet. Check each against the provider's help.
  - Q-095: Does Gmail over IMAP match the Takeout and leave Gmail unchanged? Sign in to real Gmail with an app password. Check that the special-use folders come back as Sent, Spam, Trash, Drafts, Starred, and Important, that a message in several labels is one message, that the counts match the Takeout's, and that nothing in Gmail is marked read or moved. Gmail's `X-GM-LABELS` is not used; the folders are.
  - Q-096: Is the forwarding steps' Gmail wording right? The forwarding steps name Gmail's settings and options (Forwarding and POP/IMAP, "keep Gmail's copy in the Inbox", "delete Gmail's copy", "Disable forwarding") from memory. Check them in Gmail.
  - Revisit when: Ken starts the real-provider and real-Takeout checks (D-WF-011), or a chunk prepares Uplink's first public release.
- **Q-049.** DS-APP-12 Base is built in `tools/testdata` and used through the plugin's `*_with` calls. The app always shows the shipped list. `setup-guide-missing` asserts only that the parser refuses it, until a story decides what the step shows. The other DS-APP-12 snapshots are in Q-074. From chunk 13.
  - Revisit when: a chunk touches the setup step or the DS-APP-12 snapshots.
- **Q-054.** The folder rule was decided on 2026-10-30 (D-GM-027), and DS-GM-05 states it. Spam is exercised by the Gmail mailbox and the mail reader's tests.
  - The Takeout generator's mail still has only Inbox and four user labels, so a move from a Takeout does not exercise Spam, Trash, or the flags. The next refresh that touches GM-07 can bring it in line.
  - Revisit when: the next test-data refresh that touches GM-07.
- **Q-055.** A restore or a move finishes on the next launch, and the old process may still hold its database files for a moment. Linux does not mind. On Windows a rename of an open file fails, so this needs a real run there. From chunk 19.
  - Revisit when: a Windows machine is available, or a chunk prepares the first published release.
- **Q-058.** The setup is cross-built and never run on Windows by CI. It needs a real Windows run before the first published release.
  - Revisit when: a Windows machine is available, or a chunk prepares the first published release.
- **Q-059.** When the first collaborator joins: changes through pull requests with a review and a required check run, and release tags limited to maintainers.
  - Revisit when: the first collaborator joins.
- **Q-060.** The Linux build ran here on the processor, since the VM's card is too small. From chunk 20.
  - Revisit when: a Windows machine or a capable graphics card is available, or a chunk changes the runner.
- **Q-064.** Chunk 20d ran against a stub model. How well a real model compares, explains, and keeps both addresses in a draft is not tested.
  - Revisit when: a chunk tests against a real model, or changes the assistant's prompts.
- **Q-065.** Run with `llama3.2` on Ollama 0.40.11 on 2026-11-02 and 2026-11-03. Ollama takes `response_format`, and with both tools 2 of 3 runs gave a proposal. The model cited no source, and one reply could not be read.
  - The llama.cpp runner is not tested, and it and Ollama have no retry without JSON mode. A cloud service does, after a 400.
  - Revisit when: a chunk tests against a real model, or changes the assistant's prompts, or the llama.cpp runner is first run for real.
- **Q-070.** The Catalog shows Leave Google Drive and Leave Google Photos under "Coming later" as a placeholder (UI-012), and [next-plugin.md](../research/next-plugin.md) compares the candidates. They stay until a plugin's Step 1 picks one, or the list changes.
  - Revisit when: Downlink's last chunk is done, or a new plugin's Step 1 starts.
- **Q-076.** A catalog of service guides others contribute, with some review before a link is shown. It depends on Q-075 and a trust decision.
  - Revisit when: Q-075 is resolved.
- **Q-077.** An explicit send of only the service name and the guide the user wrote waits until there is somewhere to review it. Until then GM-31 keeps the user's guide on this machine.
  - Revisit when: Q-076 is resolved.
- **Q-079.** The request, reminder, and complaint letters, and each law's deadline rule, need a careful reading against the law text and the regulators' guidance before they ship. The research is in [data-requests.md](../research/data-requests.md).
  - Revisit when: a chunk prepares Downlink's first public release.
- **Q-080.** The overview shows what is late when it opens (DR-01), but nothing tells the user while the app is closed. A calendar file per due date, a desktop notification from a background helper, or nothing more. A background helper is an app change, so it is Step 3 for the app.
  - Revisit when: the app's Step 3 reopens, or a background helper is designed.
- **Q-081.** Weekends move a due date to Monday, and holidays are not counted in the first pass (D-DR-029). The legal reading (Q-079) still confirms how they count it.
  - Revisit when: a chunk prepares Downlink's first public release.
- **Q-131.** Faults the 38p deep run found and 38p left open. On downlink-ai-on-no-model and the request steps beside the assistant (dr-requests-reply-ai, -rights-ai, -complaint, downlink-rec-remove-canaries), What came and its "things missing" box are gone, not squeezed: a flex-shrink fix changed nothing. On app-catalog and its family at narrow width, the detail is drawn over the list, so Downlink is cut and Coming later hidden. Read the DOM with the app-testing skill before changing CSS.
- **Q-131.** Revisit when: the next chunk that changes Downlink's Wait step or the catalog page
- **Q-144.** Revisit when: the next chunk that changes the Requests detail pane
- **Q-144.** 39e2a's screen run, 2026-11-24, both also so in the 2026-11-22 shots: dr-requests-letter-ai hides the user's own letter (Yours) behind the Reworded box and its buttons; dr-requests-mark scrolls so the About box is cut at the top and the mark form's note field is cut by the footer. Left out of the accept.
- **Q-149.** Revisit when: a screen-fix chunk starts, or the next deep screen run
  - Left out at CH-44's deep run, 2026-11-26. None shows a change CH-44 made; each difference predates it. `wf screens scope --names open` lists them.
  - Waiting on CH-40, which builds their frames: `gm-accounts`, `gm-guides-find`.
  - The sort button wraps to its own row while the assistant panel is open, with or without CH-44 (checked by shooting both): `gm-accounts-ai`, `gm-accounts-ai-find`, `gm-ai-tool-ask`.
  - Frame and app differ in words, links, or a button: `gm-overview`, `gm-overview-running`, `gm-overview-waiting`, `gm-overview-guided`, `gm-guides-cap`, `gm-accounts-task-gap`, `gm-accounts-other-emails`, `gm-accounts-unsubscribe`, `app-backup`, `app-gallery-guide-tabs`, and the five `app-settings-ai-*` screens, whose Connect buttons are greyed.
  - The state differs from the frame: `gm-accounts-flag`, `gm-accounts-added`.
  - CH-62's deep run, 2026-11-29, covering CH-57 to CH-62, left 104 screens out; `wf screens scope --names open` lists them. The differences these chunks caused were fixed and shot again. Those left predate them:
    - Tell your contacts: Send and Finish cut off at the panel's foot (`gmail-notify-*`).
    - Downlink requests: the letter box, the marks, and a footer note cut off at the panel's foot; Use the template greyed (`dr-requests-*`).
    - The Flag as wrong dialog draws under the list and the help strip (`gm-accounts-flag`), as on 2026-11-27.
    - The checklist's help strip shows the full legend where the frames show one line (`gm-accounts-*`).
    - Words, state, and data that differ from the frame, across Uplink, Downlink, and Settings' dialogs.
  - CH-57's deep run, 2026-11-29: 115 screens held, with the flags their readers raised not read in full. None I read shows a change the Freeorbit look made; they are state, data, and wording drift like the above. `wf screens scope --names open` lists them.
  - Two found there are not faults: a long service name wraps the sent list's row by design (`gm-guides-confirm`), and a 2,000-row list shows its scrollbar (`app-gallery-boxes`).
  - CH-60's run of its 46 screens, 2026-11-29: 7 held, none from CH-60's change.
    - Shot mid-animation, faded, since CH-58's motion: `gm-guides-review` (the open guide's steps) and `gmail-ask-guides` (the status buttons). That Reach also opens no assistant panel.
    - Frames older than the app: `app-settings-update` (no Look cards or Reduce motion), `app-settings-ai-none` (Connect), `gm-accounts-suggest` (the estimate's words), and `gm-accounts-suggested` (Explain why and Find a guide).
    - The checklist's search box is cut at its top edge on `gmail-updates-own-guides`.
  - CH-42's deep run, 2026-11-27: the flag dialog on `gm-accounts-flag` draws behind the checklist and the progress panel, its title and reason field hidden; `gmail-updates-catalog-v2` and `app-handover-sent` scroll Skip below the fold, as D-GM-208 accepts for a merged row.
  - From Q-140, still due: `gm-finish`, `gm-confirm-retire`, `gm-finish-watch-takeout`; read at CH-42's deep run, they differ from their frames in words and data.
  - Frames with AI on and Claude connected lack the Suggest categories button the app now shows beside Export (D-GM-196): `gm-accounts-found`, `gm-accounts-found-mine`, `gm-accounts-flag`, `gm-accounts-flagged`, `gm-accounts-own-guide`.
  - Screens with no frame, which a reader could not judge from their description: `gmail-gtab-first-open`, `-no-claude`, `-stopped`, `-refused`, `-cap-reached`, `-review`, `gmail-updates-midway`, `gmail-ask-guides`, `gmail-ask-why-no-model`, `gmail-overview-copying`, `downlink-handover-once`, `-removed`, `-no-uplink`.
- **Q-150.** Revisit when: the next chunk that changes DS-GM-23 small
- **Q-152.** Revisit when: a chunk that changes useLive or how a plugin's lists refresh
- **Q-153.** Revisit when: a Windows machine is available, or a chunk prepares the first published Windows release
- **Q-154.** Revisit when: a Mac is available, or a chunk prepares the first published macOS release
