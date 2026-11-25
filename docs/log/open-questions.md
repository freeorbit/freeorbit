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

## 38q

None.

## 38h

None.

## 39d

None.

## 39h

| ID | Question | Needs | From | Story | Raised |
| --- | --- | --- | --- | --- | --- |
| Q-145 | 39g2a's deep screen run left 99 screens out of its accept for older drift from their frames. Which are faults, and which frames change? | designer | developer | none | 2026-11-25 |

## Not tied to a chunk yet

| ID | Question | Needs | From | Story | Raised |
| --- | --- | --- | --- | --- | --- |
| Q-139 | dr-requests-letter-ai: after a reword the assistant shows a fixed line, not the frame's reply. Redraw the frame, or have the app reply? | designer | developer | DR-20 | 2026-11-19 |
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
| Q-062 | Which model file formats may a user bring? | developer | developer | none | 2026-10-30 |
| Q-063 | What may the assistant see beyond what a pressed control adds? | owner | developer | none | 2026-10-30 |
| Q-064 | How well does a real model compare, explain, and draft? | developer | developer | none | 2026-11-01 |
| Q-065 | Do real models and tools give proposals reliably? | developer | developer | none | 2026-11-01 |
| Q-066 | Which search server do the user docs suggest? | owner | developer | none | 2026-11-03 |
| Q-068 | Are chunk 20e's assumptions right? | owner | developer | none | 2026-11-01 |
| Q-069 | When, and with what budget, do the kit evals run? | owner | owner | none | 2026-11-08 |
| Q-070 | Which plugins come after Downlink? | owner | owner | none | 2026-11-08 |
| Q-071 | When are the test-data slips the area split found fixed? | developer | reviewer | none | 2026-11-07 |
| Q-072 | Should the reminder, complaint, and ID reply be rewordable too? | owner | developer | DR-20 | 2026-11-06 |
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
| Q-089 | Does the Takeout shape check pass on a real export? | owner | developer | none | 2026-10-30 |
| Q-090 | Does a multi-gigabyte mailbox save, copy, pause, restart, and resume? | owner | developer | none | 2026-10-30 |
| Q-091 | What does a real server say for a full mailbox or a refused message? | owner | developer | none | 2026-10-30 |
| Q-092 | Does a real export hold messages with no Message-ID? | owner | developer | none | 2026-10-30 |
| Q-093 | Where does a real Takeout put Gmail's filters, and under what name? | owner | developer | none | 2026-10-30 |
| Q-094 | Are the SMTP servers right? | owner | developer | none | 2026-10-30 |
| Q-095 | Does Gmail over IMAP match the Takeout and leave Gmail unchanged? | owner | developer | GM-26 | 2026-10-30 |
| Q-096 | Is the forwarding steps' Gmail wording right? | owner | developer | none | 2026-10-30 |
| Q-114 | Downlink's mark form and ID reply buttons scroll into view at an 800px window, not pinned like other step feet. Pin them too, or is scrolling enough? | designer | developer | DR-10 | 2026-11-14 |
| Q-120 | Once Gmail is connected over IMAP, should Bring in your mail offer a Takeout box for contacts and calendars, as the app does, or the frame's After this step note? | designer | developer | GM-01, GM-26 | 2026-11-15 |
| Q-124 | Downlink's overview: the About text names the four rights in the frame and not the app, and the app gives every block row the tallest row's height. Which? | designer | developer | DR-01 | 2026-11-15 |
| Q-125 | Adding a company: should a bad email's example line use the company's own domain (privacy@pikeforms.test), as the frame does, or a fixed privacy@company.example? | designer | developer | DR-04 | 2026-11-15 |
| Q-126 | With Prepare's help hidden, should an About this step link stay above Country, as the app shows, or nothing, as the frame does? | designer | developer | DR-02 | 2026-11-15 |
| Q-127 | On Ask: should Export show before any request is made, and the pill read the law rather than Not started, as dr-requests-ask draws? | designer | developer | DR-06 | 2026-11-15 |
| Q-128 | Request steps: due-date colour, date field width, a faint Use the template with Save the letter, and the help and status words differ from the frames. Which way for each? | designer | developer | DR-07, DR-08, DR-10, DR-13 | 2026-11-15 |
| Q-131 | Why does Downlink's What came block vanish beside the assistant, and why is the narrow catalog's detail drawn over its list? | developer | developer | DR-10, APP-03 | 2026-11-15 |
| Q-134 | Build stand-ins for gm-move (a frozen IMAP copy, still signed in) and gm-move-check-imap (a server that turns one message away), or keep both open? | developer | developer | GM-07, GM-10 | 2026-11-15 |
| Q-135 | Should a pause end a model download that waits on a stalled server, so a move or backup is not refused? | owner | developer | APP-13, APP-18 | 2026-11-15 |
| Q-140 | 40 screens the 37f deep run flagged but no one has read in full, among them Catalog boxes and Accounts assistant panes cut short. Which are faults? | designer | developer | none | 2026-11-19 |
| Q-141 | 57 screens have never been shot and accepted, 39c's 22 and the gallery's 35, and leave the due list at each merge after a deferral. Does any hold a fault? | designer | developer | none | 2026-11-23 |
| Q-143 | Is a windowed list worth it for Tell at thousands of contacts, given its memory? | owner | developer | GM-19 | 2026-11-24 |
| Q-144 | Two Requests detail panes cut their content at 1280x800: is each a fault to fix? | designer | developer | DR-11 | 2026-11-24 |

- **Q-139.** The app says "The reworded letter is beside yours. Nothing changes until you choose Use this." where the frame shows the model's reply naming what it kept. Found in 37f's rerun; the address field clipping there is fixed.
  - Revisit when: the next Downlink assistant chunk, or the designer's next frame review.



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
- **Q-075.** What "mature enough to open source" means (D-APP-007), and which license. How a community plugin is reviewed, signed, revoked, and sandboxed (the plugin API is the boundary a sandboxed format replaces). Whether a community plugin can ship its own assistant tools, and how they are constrained. APP-28 is the story, and the channel rules are in [decisions](decisions/).
  - Revisit when: open sourcing is planned, or a chunk takes up APP-28.
- **Q-076.** A catalog of service guides others contribute, with some review before a link is shown. It depends on Q-075 and a trust decision.
  - Revisit when: Q-075 is resolved.
- **Q-077.** An explicit send of only the service name and the guide the user wrote waits until there is somewhere to review it. Until then GM-31 keeps the user's guide on this machine.
  - Revisit when: Q-076 is resolved.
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
- **Q-114.** Revisit when: the next chunk that changes the Wait step
- **Q-120.** Revisit when: the next chunk that changes what Prepare's Bring in your mail step offers (39g1 only restyled its files table, so Ken kept it open)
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
- **Q-134.** Revisit when: a chunk touches the IMAP copy stand-in or GreenMail
- **Q-135.** Revisit when: a chunk touches the model download or pause_all_jobs, or a user reports a move refused while downloading
- **Q-140.** Revisit when: a screen-fix chunk starts, or the next deep screen run; wf screens scope --names open lists them
- **Q-140.** 38v's deep run, 2026-11-21: readers flagged 21 more as frame differences, left out of the accept unread in full: app-confirm-delete-data, app-catalog-new-permission, app-settings, app-settings-custom, app-restore-done, app-move-folder, app-settings-update, app-uplink-off, app-large, gm-prepare, gm-prepare-setup, gm-finish, gm-confirm-retire, gm-finish-watch-takeout, gm-ai-closed, gm-ai-panel, gm-ai-cloud, gm-ai-no-model, gm-prepare-ai, gm-ai-reply, gmail-ask-providers. The 38v ones read in full (gm-prepare-done, gm-finish-done, gm-finish-watch, gm-prepare-files-replace, gm-ai-instructions, app-moving) showed no fault from the schema reset; their differences predate it.
- **Q-140.** 38r, 2026-11-22: 38r reads in full the screens its eight redrawn frames show and accepts them; the rest stay here for a screen-fix chunk (Ken).
- **Q-140.** 38r's read, 2026-11-22: 18 of its 21 screens accepted. Left open, as likely app faults at 1280x800 (Ken): gm-accounts-tell-guided (steps 3 and 4 run past the message panel, no scroll sign; a stray "." line in the body), gm-accounts-ai-find and gm-ai-tool-ask (with the assistant open the detail is squeezed: "No guide yet" clipped, Write and Find out of view). Their frames also predate D-DS-048's layout.
- **Q-140.** 37s's deep run, 2026-11-22: 241 accepted; left open with the three above, as faults (Ken): gmail-assess-file-gone (a moved Takeout file still reads "0 B. The file is unchanged", with no choose again or forget) and gm-accounts-edit-guide (Cancel and Save out of view under a cut-off empty section). All five go to chunk 38x.
- **Q-140.** 38x, 2026-11-22: the five named faults are fixed and accepted. The other screens were accepted at 38z2 on a pixel comparison with a pre-38z baseline, not read against their frames, so whether any of them is a fault is still open.
- **Q-141.** Revisit when: the next screen review run: run them by name beside it
- **Q-141.** Ken deferred them with 39b1's review, and again with 39b2's, both 2026-11-23. A deferral keeps only screens that have a mark (the kit fault in the troubleshooting log), so their names are kept here.
- **Q-141.** Ken deferred them again with 39d's review, 2026-11-24, with the 379 due screens.
- **Q-141.** 39e1, 2026-11-24: Ken chose a run of 39e1's 14 screens; 13 accepted. app-gallery-boxes is left out: the gallery frames draw every Box row shorter than the app, the new windowed sample too (4 rows in the app, 5 in the frame).
- **Q-141.** 39e2a, 2026-11-24: app-gallery-boxes and app-gallery-groups left out again: the gallery frames draw rows shorter than the app, the windowed samples too.
- **Q-141.** 39e2b, 2026-11-24: app-gallery-boxes left out again, for the same row-height drift.
- **Q-141.** 39g2a's deep run, 2026-11-25, shot every one of them; the ones read as their frames were accepted, the rest are in Q-145. The Box row height (48 in the app, 32 in the frames) goes to 39g2b at Ken's ask.
- **Q-145.** Settings and catalog, 2026-11-25: app-settings-ai-none, -download, -local, -ollama, -remote, -cloud-setup, -cloud, -cloud-default, -claude, -claude-setup, app-settings-tool-empty, app-settings-tool (scrolled lower, Claude's Connect greyed, tool rows laid out otherwise); app-confirm-cloud; app-catalog, app-catalog-install, app-catalog-tools (What it will use cut in a short scroll box).
- **Q-145.** App, other: app-use-folder and app-move-folder (a long path wraps), app-confirm-update (nothing running, not the running state), app-handover (a scrollbar), app-restore-done (two items, not three), app-moving (no sign of the cut-off move in view); gallery: app-gallery-fields (widths), app-gallery-select-open (clear button and focus), app-gallery-guide-tabs (a focus ring), app-gallery-groups and app-gallery-boxes (Box row height, 39g2b).
- **Q-145.** Uplink Move and Prepare: gm-move-imap-contacts, gm-move-connect, gm-move-connect-refused, gm-move-contacts (step notes worded otherwise), gm-move-forward-on, gm-move-filters, gm-move-filters-none (Next: Accounts in the header), gm-prepare-files-replace (another step behind the dialog), gm-overview-waiting (Filters and labels not done), gmail-move-copy-paused (0 done so far beside 432 of 851), gmail-provider-repicked (an address breaks mid-word; an old note).
- **Q-145.** Uplink Accounts, Guides and Finish: gm-accounts-send (add field closed), gm-accounts-task-gap (no help link), gm-accounts-other-emails (Flag as wrong), gm-accounts-ai and gm-accounts-ai-find (scrolled, other words), gm-guides-confirm (stacked rows), gm-guides-review (no cost on the run), gm-guides-discard and gm-guides-edit (wrong state), gm-finish, gm-finish-watch, gm-finish-watch-takeout, gm-finish-backup, gm-finish-retire-waiting, gm-finish-done (Watch line worded and coloured otherwise), gm-ai-instructions (note missing, text cut), gm-ai-cloud (Suggested list), gmail-gtab-stopped, gmail-gtab-refused, gmail-gtab-cap-reached (no stopped, refused or cap note), gmail-ask-why, gmail-ask-guides, gmail-ask-notify, gmail-ask-why-no-model (assistant not open), gmail-watch-stopped (no stopped sign).
- **Q-145.** Uplink Tell, likely faults: gmail-notify-ready, gmail-notify-twelve-picked, gmail-notify-copy-skipped, gmail-notify-told-none, gmail-notify-picked, gmail-notify-all-sent, gmail-notify-typical (the connect box shows over the picker, which is cut off at the window's foot).
- **Q-145.** Downlink: dr-prepare-country-open (scroll), dr-prepare-not-covered (About this step link), dr-prepare-companies (empty, test list not loaded), dr-prepare-companies-list (known drift), dr-prepare-add (example address), dr-prepare-from-uplink (status and rows), dr-requests-ask (pill, no Export, wording), dr-requests-letter-moved (template words), dr-requests-mark, dr-requests-id, dr-requests-extended (cut off at the foot), dr-requests-dates, dr-requests-answered (wording), dr-requests-reminder, dr-requests-complaint (Use the template greyed), dr-confirm-remove (backdrop), dr-requests-reply-ai, dr-requests-rights-ai, dr-requests-letter-ai (assistant layout), downlink-ai-on-no-model (What came cut off), downlink-ai-on-local, downlink-ai-on-cloud, downlink-ai-on-drafted (the assistant button sits off the panel edge), downlink-fu-reminded-day14, downlink-rec-long-letters (state).
- **Q-145.** 39g2b's deep run, 2026-11-26: 280 accepted; 88 left out. Read in full: none comes from 39g2b's lists. Likely faults, beside the Tell ones: gm-accounts-flagged (Check for newer steps clipped), gm-accounts-ai-find and gm-ai-tool-ask (the list's search clipped under the no-guide strip), dr-requests-extended (mark buttons clipped), dr-requests-letter-ai (Yours squeezed out), app-paused-resume (Resume lands on Scan, not the checklist at item 0007), gm-guides-confirm (Fetch 39 guides beside 31 services).
- **Q-145.** Newly left out at 39g2b, older drift: app-backup and app-restore (fields full width), gm-accounts-own-guide, gm-accounts-edit-guide, gm-accounts-found, gm-accounts-found-mine, gm-accounts-flag, gm-accounts-no-guide, gm-accounts-added, gm-confirm-remove-service, gm-confirm-retire, gmail-gtab-first-open, gmail-gtab-no-claude, gmail-gtab-review, dr-requests-letter-offer, dr-prepare-companies (search results box taller than its rows), downlink-ai-off-no-model.
  - The gallery's 35: every row under Gallery in the [App screen list](../app/design/screens.md#gallery).
  - 39c's, App: `app-handover-loading`, `app-launch`, `app-launch-failed`, `app-not-found`.
  - 39c's, Downlink: `dr-prepare-companies-needs-residence`, `dr-prepare-companies-no-match`, `dr-prepare-companies-none`, `dr-requests-none`.
  - 39c's, Uplink Accounts and Guides: `gm-accounts-checklist-none`, `gm-accounts-scan-needs-archive`, `gm-accounts-scan-none`, `gm-accounts-tell-loading`, `gm-accounts-tell-needs-archive`, `gm-guides-find-none`, `gm-guides-review-none`, `gm-guides-shiplist-none`.
  - 39c's, Uplink's other parts: `gm-finish-failed`, `gm-move-failed`, `gm-move-needs-prepare`, `gm-prepare-providers-loading`, `gm-prepare-setup-none`, `gm-prepare-size-none`.
- **Q-143.** Revisit when: a chunk touches Tell's list, or a user reports thousands of contacts
- **Q-143.** 39e, 2026-11-24: with 5,000 made-up contacts the dev app's web process goes from 420 MB to about 1.4 GB on opening Tell, and one tick passes the test app's 1.5 GB cap; at 1,000 it adds about 220 MB. Ken dropped the 5,000 timing (D-GM-183).
- **Q-144.** Revisit when: the next chunk that changes the Requests detail pane
- **Q-144.** 39e2a's screen run, 2026-11-24, both also so in the 2026-11-22 shots: dr-requests-letter-ai hides the user's own letter (Yours) behind the Reworded box and its buttons; dr-requests-mark scrolls so the About box is cut at the top and the mark form's note field is cut by the footer. Left out of the accept.
