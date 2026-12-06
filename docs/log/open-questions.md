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
| Q-164 | May each look supply its own backdrop, and may a community look ship a picture or only gradients? | owner | designer | none | 2026-12-05 |

- **Q-044.** Alongside the plugin catalog's open question (Q-075). Step 3.
- **Q-046.** Such as the W3C design tokens format or our own TOML. Step 3.
- **Q-078.** When it exists: file shape, where it is stored, how a bad file is refused, and whether one file holds both appearances. An imported theme uses the token names and adds no second way to style the app. APP-26 leaves it out. Chunk 36's community themes (D-DS-030) may cover it.
- **Q-164.** Raised by Ken, 2026-12-05, on the nebula-final page. Nebula's sky is one value, `--sky`, so a look could supply its own. Community looks are data only today, so a picture needs its own check. With Q-046.

## CH-82: Launch posts

| ID | Question | Needs | From | Story | Raised |
| --- | --- | --- | --- | --- | --- |
| Q-162 | Where should the launch posts go, and what should each say? | owner | developer | none | 2026-12-03 |

- **Q-162.** Ken wants a detailed research pass on where to post before drafting anything; the posts stay out of the repo. Drafts from 2026-12-03 sit outside the repo as a starting point.
  - The research is in [launch-channels.md](../research/launch-channels.md), 2026-12-04. Privacy Guides' forum and r/opensource are closed to Freeorbit, and Hacker News posts must be written by hand.
  - Revisit when: the research runs, before the posts go out.

## CH-53: Go public

| ID | Question | Needs | From | Story | Raised |
| --- | --- | --- | --- | --- | --- |
| Q-075 | When is the app open sourced, under which license, and how are community plugins trusted? | owner | developer | APP-28 | 2026-10-30 |


- **Q-075.** What "mature enough to open source" means (D-APP-007), and which license. The licence is decided (D-APP-099); when to open source, and community plugin trust, stay open. How a community plugin is reviewed, signed, revoked, and sandboxed (the plugin API is the boundary a sandboxed format replaces). Whether a community plugin can ship its own assistant tools, and how they are constrained. APP-28 is the story, and the channel rules are in [decisions](decisions/). Ken's idea, 2026-11-28: community plugins are installed from a marketplace.


## CH-75

None.

## Not tied to a chunk yet

| ID | Question | Needs | From | Story | Raised |
| --- | --- | --- | --- | --- | --- |
| Q-047 | Do the real-provider and real-Takeout checks pass (D-WF-011)? | owner | developer | none | 2026-10-30 |
| Q-049 | What does the setup step show when the provider snapshot is missing? | owner | developer | none | 2026-10-30 |
| Q-054 | When does the Takeout generator's mail get Spam, Trash, and the flags? | developer | developer | none | 2026-10-30 |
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
| Q-150 | Build DS-GM-40's GT21 (three services with only mail I wrote, one with the assistant's yes), moved out of CH-42 by D-GM-217? | developer | developer | GM-36, GM-42 | 2026-11-27 |
| Q-152 | How should a row leaving a list fade out, when plugin lists update from live data and nothing knows which row left? | developer | developer | APP-26 | 2026-11-29 |
| Q-153 | On Windows, should our own Maximize button open Snap Layouts, through a tauri-plugin-frame fork, a new library? | developer | owner | APP-39 | 2026-11-29 |
| Q-154 | On macOS, should the app's own title bar use Overlay with the traffic lights at the left, the sidebar's brand row stepping clear of them? | developer | owner | APP-39 | 2026-11-29 |
| Q-155 | Which scenarios should hold three moments their frames draw: an update while a job runs, a copy check with a differing folder, a paused copy still signed in? | developer | owner | none | 2026-11-29 |
| Q-157 | Who renews freeorbit.org's security.txt, which expires a year after CH-55, and should a check warn a month before? | developer | owner | none | 2026-11-29 |
| Q-158 | On GNOME on Wayland, does Reduce motion follow the system when its animations are off? | developer | developer | none | 2026-12-01 |
| Q-167 | Which of the frame-to-app gaps from CH-83's deep screen run get a screen-fix chunk? None come from the look; the list is in the note. | designer | developer | none | 2026-12-05 |
| Q-168 | On Windows and macOS, should Solid panels follow the system's reduce-transparency setting, as Reduce motion follows its own? | designer | developer | APP-26 | 2026-12-06 |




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
  - Revisit when: Ken starts the real-provider and real-Takeout checks (D-WF-011). Not a launch blocker (D-APP-162).
- **Q-049.** DS-APP-12 Base is built in `tools/testdata` and used through the plugin's `*_with` calls. The app always shows the shipped list. `setup-guide-missing` asserts only that the parser refuses it, until a story decides what the step shows. The other DS-APP-12 snapshots are in Q-074. From chunk 13.
  - Revisit when: a chunk touches the setup step or the DS-APP-12 snapshots.
- **Q-054.** The folder rule was decided on 2026-10-30 (D-GM-027), and DS-GM-05 states it. Spam is exercised by the Gmail mailbox and the mail reader's tests.
  - The Takeout generator's mail still has only Inbox and four user labels, so a move from a Takeout does not exercise Spam, Trash, or the flags. The next refresh that touches GM-07 can bring it in line.
  - Revisit when: the next test-data refresh that touches GM-07.
- **Q-059.** When the first collaborator joins: changes through pull requests with a review and a required check run, and release tags limited to maintainers.
  - Revisit when: the first collaborator joins.
- **Q-060.** The Linux build ran here on the processor, since the VM's card is too small. From chunk 20. The Windows pass on 2026-12-01 answered the Windows half on the processor: models offered, a small one downloads and answers, and one bigger than the free space is warned about. A graphics card is still untested.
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
  - Revisit when: the legal reading is done, or 0.2.0 is prepared. Not a launch blocker (D-APP-162).
- **Q-080.** The overview shows what is late when it opens (DR-01), but nothing tells the user while the app is closed. A calendar file per due date, a desktop notification from a background helper, or nothing more. A background helper is an app change, so it is Step 3 for the app.
  - Revisit when: the app's Step 3 reopens, or a background helper is designed.
- **Q-081.** Weekends move a due date to Monday, and holidays are not counted in the first pass (D-DR-029). The legal reading (Q-079) still confirms how they count it.
  - Revisit when: the legal reading (Q-079) is done. Not a launch blocker (D-APP-162).
- **Q-131.** Faults the 38p deep run found and 38p left open. On downlink-ai-on-no-model and the request steps beside the assistant (dr-requests-reply-ai, -rights-ai, -complaint, downlink-rec-remove-canaries), What came and its "things missing" box are gone, not squeezed: a flex-shrink fix changed nothing. On app-catalog and its family at narrow width, the detail is drawn over the list, so Downlink is cut and Coming later hidden. Read the DOM with the app-testing skill before changing CSS.
- **Q-131.** Revisit when: the next chunk that changes Downlink's Wait step or the catalog page
- **Q-144.** Revisit when: the next chunk that changes the Requests detail pane
- **Q-144.** 39e2a's screen run, 2026-11-24, both also so in the 2026-11-22 shots: dr-requests-letter-ai hides the user's own letter (Yours) behind the Reworded box and its buttons; dr-requests-mark scrolls so the About box is cut at the top and the mark form's note field is cut by the footer. Left out of the accept.
- **Q-150.** Revisit when: the next chunk that changes DS-GM-23 small
- **Q-152.** Revisit when: a chunk that changes useLive or how a plugin's lists refresh
- **Q-153.** Revisit when: a Windows machine is available, or a chunk prepares the first published Windows release
- **Q-154.** Revisit when: a Mac is available, or a chunk prepares the first published macOS release
- **Q-155.** Revisit when: a chunk that refreshes Uplink's or the app's test data
- **Q-157.** Revisit when: October 2027, or the next chunk that touches site/public
- **Q-158.** On GNOME on X11 it does not, and neither do Ubuntu's own GTK3 apps: GTK keeps Animations on (CH-73, desktop-checklist.md). Wayland was not checked, as the VM has no GPU.
  - Revisit when: an installed GNOME on Wayland is available, or a chunk changes how the app reads the system's motion setting.
- **Q-167.** Revisit when: the next chunk that fixes screens. Its other trigger, before CH-84's re-shoot, passed untouched (Ken, ch85-start page, 2026-12-06).
  - Readers flagged these on 2026-12-05; the layout check and the Deep orbit pictures from main show none come from the look. Ken accepted the run with them logged here for a later screen-fix chunk (CH-83).
  - Frames short of the app: the setup frames and app-privacy, app-folder-missing draw no window buttons; the Assistant settings frames draw no Settings button or status bar; Uplink Accounts frames draw no help legend rows and pin search and filters where the app's left column scrolls as one.
  - Reach or state: app-settings-tool, app-settings-tool-empty, app-settings-ai-cloud-setup, app-catalog-tools, gm-accounts-ai, gmail-updates-midway open scrolled; gmail-imap-connected and gmail-imap-over-takeout say Disconnected; gmail-assess-forgotten still shows the archive; gmail-move-copy-paused says 0 done beside 432 of 851; gmail-gtab-stopped and gmail-gtab-refused show no stopped or refused note; gm-confirm-replace-guide has the panel open.
  - gm-guides-run cannot be shot: on `gmail-gtab-first-open` the Accounts page has no Guides tab, so its Reach stops at `click Guides`.
  - Layout: app-settings-tool's sparkle button over the Ollama row; Uplink's assistant panel squeezes the provider cards; gm-accounts-tell lists shorter than the frame; the support card reads "no ads,no investors".
- **Q-168.** D-DS-215 keeps Solid panels a plain Off and On, since WebKitGTK on Linux matches neither value of `prefers-reduced-transparency`. Windows has Transparency effects, and WebView2 may report it; neither was checked.
  - Revisit when: a Windows machine or a Mac is available, or a chunk prepares the first published Windows or macOS release.
