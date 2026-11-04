# Build order

The order every area's stories are built in, chunk by chunk. To work on a chunk, read [Chunks](#chunks), its area, and its open questions, not the whole file.

- **Chunk:** one small piece of the build. A few whole stories, built, tested, reviewed, and committed together. It ends with every check passing, and leaves pieces the next chunks reuse.
- **Area:** the app or one plugin. Its order is made at the end of its Step 3 and refreshed at each chunk start.
- **Elsewhere:** other words are in [the docs index](../README.md#words-we-use). Story IDs are from [app stories](../app/user-stories.md) and each plugin's stories, such as [Gmail stories](../plugins/uplink/user-stories.md). How to run the checks is in [development.md](../workflow/development.md). Finished chunks are in [chunks-done.md](chunks-done.md).

## How a build order is made

- **Shared before specific.** App pieces come before the plugins that need them. Every plugin needs the shell, the catalog, and the plugin lifecycle, and they produce the first ui-kit pieces.
- **A service is built with its first user.** A shared service arrives with the first story that needs it, not in a chunk of its own.
- **Fewest outside dependencies first.** A part that needs only local data comes before one that needs the network, an account, or a new library.
- **Whole stories.** A chunk ships whole stories, and leaves pieces the next chunks reuse.
- **Opt-in extras last.** Every story works with AI off, so the opt-in and a plugin's AI tools come after its journey is complete.
- **A new library is asked about at the start of its chunk**, as the rules require. The chunk lists the ones it is likely to need.
- **Test data with the chunk.** Each chunk adds the synthetic data its stories need, in `tools/testdata`. Tests and the app use that output, and real personal data is never used.
  - That means scenarios for new journey points, generator support for the spec's datasets, and fixtures the generator writes for edge cases.
  - The process is in [test-data-process.md](../workflow/test-data-process.md).

## Making or updating an area's order

1. At the end of the area's Step 3, list its stories and what each needs: app pieces, libraries, the network, and other stories. An app piece that does not exist yet is an app story, and gets an app chunk.
2. Group whole stories into chunks, and order them by the rules above.
3. Add the rows to [Chunks](#chunks) with the area and the next free numbers, counting those in [chunks-done.md](chunks-done.md). Numbers name a chunk and are not always the build sequence: chunk 21 was built before 19. A row that goes ahead of a not-started chunk says so.
4. In the area's section under [Areas](#areas), add a short "Why this order" and a map. An app chunk the area needs is a node in its map.
5. Ask Ken once about the order, along with any app chunks it adds.
6. At each [chunk start](../workflow/four-steps.md#chunk-start), put a new or changed story into a chunk or a new row, and ask in the same set of questions.

## Areas

Each area has a row in this table and a section below from its Step 1. A cell starts with one of four words: Done, Waiting on Ken, In progress, or Not started. Then comes the date, and what it waits on, if anything. `pnpm doc:check` holds each cell to those words. Update the cell when a step starts or finishes, and add a dated line to the area's History. Build is Step 4: its chunks are in [Chunks](#chunks), and then in [chunks-done.md](chunks-done.md).

| Area | Stories | Frames | Architecture | Build |
| --- | --- | --- | --- | --- |
| [App](#app) | Done 2026-11-04 | Done 2026-11-04 | Done 2026-11-03 | Waiting on Ken: APP-27, its first real run |
| [Uplink](#uplink) | Done 2026-11-04 | Done 2026-11-04 | Done 2026-11-02 | In progress: GM-33 |
| [Downlink](#downlink) | Done 2026-11-04 | Done 2026-11-04 | Not started | Not started |

### App

History:

- 2026-10-27: [architecture](../app/architecture.md) done.
- 2026-10-29: stories done, and [frames](../design/frames/app) accepted.
- 2026-10-30: APP-25 and APP-29 to APP-32 accepted, and the chunk 19, 19b, and 20 frames.
- 2026-10-31: the chunk 20b frames accepted.
- 2026-11-03: APP-32, APP-33, and the chunk 25 frames accepted. APP-27 split into APP-27 and APP-34 to APP-36, stories accepted, no frames, and the [release architecture](../app/architecture.md#releases) done.
- 2026-11-04: APP-37 and `app-handover` accepted.
- 2026-11-04: chunk 19i done: the app icon, concept N, with its frames accepted.
- 2026-11-04: 19e split: 19e publishes on GitHub (APP-27), and 19j sets up the update host (APP-38). Both stories accepted, no frames.
- 2026-11-04: chunk 19e started.
- 2026-11-04: chunk 19e built and reviewed. It waits on its first real run, `v0.1.0-rc.2`.

Why this order:

- The shell, the catalog, and the plugin lifecycle come first, because every plugin stands on them.
- Appearance came with the settings page in chunk 6, not in a later chunk that redraws every screen, since plugin screens use the shared color tokens.
- Chunks 15b and 17b apply to every screen built so far, so they depend on no one chunk.
- Chunks 20 to 20f come after a plugin's journey is complete, and are on that plugin's map. They run in order of outside dependencies: what is on this computer, then downloads, then the panel, then the cloud.

```mermaid
flowchart TD
  c1[1 Skeleton] --> c2[2 Shell and first run]
  c2 --> c3[3 Catalog and install]
  c3 --> c4[4 Turn off, uninstall, delete data]
  c3 --> c5[5 Journey state and plugin overview]
  c5 --> c6[6 Settings basics]
  c4 --> c19[19 Backup, restore, storage move]
  c4 --> c19b[19b Updates]
  c19b --> c19c[19c Versions and build]
  c19c --> c19d[19d Sign, stage, pre-release]
  c19d --> c19e[19e Publish on GitHub]
  c19e --> c19j[19j Update host]
  c6 --> c21[21 Appearance customization]
```

### Uplink

History:

- 2026-10-29: stories accepted, and [architecture](../plugins/uplink/architecture.md) done.
- 2026-10-30: [frames](../design/frames/uplink) accepted.
- 2026-11-01: the chunk 20d and 20e frames accepted.
- 2026-11-02: the [test-data spec](../plugins/uplink/test-data.md) accepted.
- 2026-11-03: GM-29 and `gm-ai-tool-ask` accepted.
- 2026-11-04: GM-33 and `gm-accounts-send` accepted.

Why this order: the scan and the checklist need only the archive, so they come before moving mail, which also needs the new mailbox, IMAP, and TLS. The advanced IMAP door comes after the move because it reuses the move's client.

```mermaid
flowchart TD
  c5[5 App: journey state and plugin overview] --> c7[7 Choose a provider]
  c5 --> c8[8 Takeout archive and jobs]
  c6[6 App: settings basics] --> c8
  c8 --> c9[9 Scan]
  c9 --> c10[10 Categories and order]
  c10 --> c11[11 Checklist status]
  c11 --> c12[12 Service guide]
  c7 --> c13[13 New mailbox setup]
  c13 --> c14[14 Move mail, contacts, calendar]
  c8 --> c14
  c14 --> c15[15 Forwarding and filters]
  c11 --> c16[16 Notify contacts]
  c13 --> c16
  c12 --> c17[17 Monitor and retire]
  c14 --> c17
  c6 --> c18[18 Advanced doors]
  c14 --> c18
  c17 --> c20[20 App: AI setting and local runner]
  c20 --> c20b[20b App: model download]
  c20 --> c20c[20c App: panel and plugin helper]
  c20b --> c20c
  c20c --> c20d[20d Gmail questions and drafts]
  c20c --> c20e[20e Guide proposals]
  c20c --> c20f[20f App: cloud models]
  c12 --> c22[22 Catalog tool]
```


### Downlink

History:

- 2026-11-04: [stories](../plugins/downlink/user-stories.md) and [flows](../plugins/downlink/user-flows.md) accepted, with APP-37 and GM-33 for the hand-over from Uplink. [Frames](../design/frames/downlink) accepted, with `app-handover` and `gm-accounts-send`.

## Chunks

What is left to build or check, by where it stands. A finished chunk moves to [chunks-done.md](chunks-done.md), with what it delivered. The detail is in [decisions.md](decisions.md) and the frames.

Status is one of the words below, and `pnpm doc:check` holds a row to its group. A chunk is In progress from its chunk start. It is Waiting when it is built and something about the chunk itself is left to check, named in Detail. It is Done when nothing is. A check that waits on real providers stays under [Open questions](#open-questions), and does not hold a chunk at Waiting.

### In progress

None.

### Waiting

| Chunk | Stories | Area | What it builds | Likely new libraries | Status | Detail |
| --- | --- | --- | --- | --- | --- | --- |
| 19e. Publish on GitHub | APP-27 | App | Publishes a tried draft as a GitHub release or pre-release, after a check that it holds every file. The notes say the version does not update itself. | None | Waiting | Split from the update host on 2026-11-04. Waits on its first real run, `v0.1.0-rc.2`, after the merge. |

### Not started

| Chunk | Stories | Area | What it builds | Likely new libraries | Status | Detail |
| --- | --- | --- | --- | --- | --- | --- |
| 19j. Update host | APP-38 | App | Copies a published release to the update host, feed last, and sets the update address and public key. | None | Not started | Waits on the host and on the repo going public. |

## Open questions

The one place for every question the app and its plugins have not settled: design, product, test data, and things to check. Do not treat one as a decision. When Ken answers, the answer goes in [decisions.md](decisions.md), and the item moves to [questions-resolved.md](questions-resolved.md) with the date. A question that blocks a chunk sits under that chunk. A question for an area with no chunks yet sits under "Not tied to a chunk yet", named for that area, until its Step 3.

### Chunk 7: choose a provider

- **Provider copy.** The privacy and encryption lines in `plugins/degoogle-gmail/data/providers.toml` are draft copy. The free tiers and custom domains were rechecked on 2026-10-28, those two lines were not.

### Chunk 13: new mailbox setup

- **International domains.** A domain with accented or non-Latin letters is refused for now. Accepting it needs the `idna` crate, a new dependency.
- **Synthetic provider snapshots.** D12 Base is built in `tools/testdata` and used through the plugin's `*_with` calls. The app always shows the shipped list. `setup-guide-missing` asserts only that the parser refuses it, until a story decides what the step shows. The other D12 snapshots are under "Unbuilt test data" below.
- **Signup notes.** The per-provider line under "create the account" in `data/providers.toml` was written from memory on 2026-10-29. Check each against the provider's signup page.
- **Mailfence signup page.** The Mailfence site blocked the check on 2026-10-29, so its setup button opens the home page. Confirm the signup address and set `signup` in `data/providers.toml`.

### Chunks 14 and 14b: move

- **Proton and Tuta import steps.** The frames name Proton's import page, contacts, and calendar in general terms. The exact pages, and whether each takes an mbox, a vCard, and an iCal file, are checked against Proton's and Tuta's help before the step text and links ship. The step buttons open each provider's app (`mail_import`, `contacts_import`, `calendar_import` in `data/providers.toml`), not a checked import page.
- **IMAP servers and limits.** `imap_host` and `app_password_page` in `data/providers.toml` were written from memory on 2026-10-30. Check each against the provider's help, which plans allow IMAP, and each plan's IMAP and SMTP limits.
- **Folder list for the test data.** The rule was decided on 2026-10-30, and D05 states it. Spam is exercised by the Gmail mailbox and the mail reader's tests. The Takeout generator's mail still has only Inbox and four user labels, so a move from a Takeout does not exercise Spam, Trash, or the flags. The next refresh that touches GM-07 can bring it in line.

### Chunk 19: backup, restore, storage move

- **Windows restart.** A restore or a move finishes on the next launch, and the old process may still hold its database files for a moment. Linux does not mind. On Windows a rename of an open file fails, so this needs a real run there.

### Chunk 19b: updates

- **A real AppImage.** 19b replaced a stand-in file through the updater, with a signed payload. `v0.1.0-rc.1` (2026-11-03) is the first signed pair of real installers, as a draft pre-release. An update from one real AppImage to the next, and its restart, still wait for a second version and the host, as does the Windows installer path.

### Chunks 19c to 19e: releases

- **Domain and host (19j).** The update address is on a domain Ken owns (decided 2026-10-30). Ken has a home server and a domain, and may buy a separate domain after the rename. Which domain, and what serves the files, is still needed. Once the repo is public, GitHub's own `releases/latest/download/latest.json` is another option, with no server to run. It would need `latest.json` to carry full addresses, and would tie every shipped copy to GitHub and the repo name. Ken decides when 19j starts. 19j sets `UPDATE_ADDRESS` and `UPDATE_PUBLIC_KEY` in `apps/desktop/src-tauri/src/commands/update.rs`. Until then the app says it cannot update itself yet.
- **The rename before a public release.** Chunk 19f renamed the identifier to `org.freeorbit.desktop` (2026-11-03). It names the data folder and the updater's target, so it stays fixed from the first published release. `v0.1.0-rc.1` was built as Dealphabet, and an install of it keeps its data in the old folder, which the renamed app does not read.
- **Unpinned build downloads.** Closed by chunk 19h (2026-11-03): the AppImage tools are checked against recorded hashes, and the Windows SDK and CRT are pinned and checked as a tree. See [releasing.md](../workflow/releasing.md#build-tools).
- **Actions minutes.** The first test build, cold, took 28 minutes on 2026-11-03 (run 41605791856): 3 to build cargo-xwin, 13 for the AppImage, 11 for the Windows setup. A warm build, the `v0.1.0-rc.1` tag, took 7 minutes. At this size a release costs under 30 of the free plan's 2,000 minutes a month, so nothing else needs to move off CI.
- **An older Linux system.** The AppImage needs glibc 2.39. On an older system it fails with a library error before any window opens, so the app cannot explain itself. The README and release notes say it, and a launcher check that shows a plain message could come later.
- **A Windows run.** The setup is cross-built and never run on Windows by CI. A first install, an update, and the restart need a real Windows run before the first published release.
- **Branch protection.** When the first collaborator joins, protect `main`: changes through pull requests with a review and a required check run, and release tags limited to maintainers.

### Chunk 20 to 20f: AI

- **Windows runner and a card that can hold the model.** The Linux build ran here on the processor, since the VM's card is too small. The Windows build and running on a graphics card are not tested.
- **Low disk space.** A full disk stops a download with a plain save error. The app does not check the space first.
- **Your own model file.** The runner is answered (an Ollama already on the computer, or a downloaded llama.cpp server). Bringing your own model file depends on which formats the runner is set up for.
- **What the assistant may see** beyond 20d. Chunk 20d shows only what a pressed control adds (decided 2026-11-01). Checklist-wide questions and message contents stay undecided.
- **Real models.** Chunk 20d ran against a stub model. How well a real model compares, explains, and keeps both addresses in a draft is not tested.
- **Real models and tools for proposals.** Run with `llama3.2` on Ollama 0.40.11 on 2026-11-02 and 2026-11-03. Ollama takes `response_format`, and with both tools 2 of 3 runs gave a proposal. The model cited no source in those runs, and one reply could not be read. The llama.cpp runner is not tested, and it and Ollama have no retry without JSON mode. A cloud service does, after a 400.
- **Real page text for proposals.** Tested on 2026-11-03 with a throwaway server of our own that searches DuckDuckGo and reads the top 3 pages, as chunk 25's steps would, with `llama3.2` on Ollama. With real page text, PayPal's guide matched PayPal's help page, its source passed the rules, and no link was marked. Spotify's steps were plausible, with no source. Amazon's came back as broken steps with stray JSON, and Save was still offered. LinkedIn had no answer after 22 seconds. So the design holds, and the quality depends on the model and the pages. Chunk 25 refuses a reply with broken steps.
- **A ready-made search server for the user docs.** The app never installs or starts a tool server, so this does not hold chunk 25. Our own test server is not something to ship or recommend. mcp-searxng is the tested candidate, below. Pick one when user docs first say what to run.
- **mcp-searxng in Podman.** Tested on 2026-11-03: `isokoliuk/mcp-searxng:2.9.0` over `searxng/searxng:2026.11.1-10db664f1`, in one pod on 127.0.0.1, with JSON turned on in SearXNG. The app connected and found 4 tools. Read a web page matched `web_url_read` by itself. Search the web asked for a pick, as `searxng_search_suggestions` also says search, and worked once `searxng_web_search` was chosen. Searches for Spotify, PayPal, LinkedIn, and Amazon put the service's own help page first. Three of the four replies have a Google thumbnail address among their first 3 addresses, so it takes one of the 3 page reads, and the server cannot leave thumbnails out. In the app, Find on Spotify with `llama3.2` on Ken's Ollama asked before the search and before the reads, then gave a proposal in about 10 seconds. Its reads were the help page, a Brave thumbnail, and a YouTube video. The proposal cited the help page, but held one step of the page's several, a link to the support home, and the source label "Page title". So the server works for chunk 25, and the guide's quality still depends on the model. The app now passes over picture and video addresses when it picks the pages to read. Run again, Spotify's 3 reads were the help page, a community article, and the account page. Three Finds then gave an unreadable reply, one step, and 7 steps close to the help page, with the model's own numbers before the app's.
- **A model per task.** Using local for one control and cloud for another, on its own, is not designed (2026-11-02). A plugin uses one model until the user changes it. It waits for a real need.
- **20e assumptions, for correction.** No sign-in token for the tool server. When the tool fails, the panel says so and no model is asked. A reply that cannot be read as a proposal shows an error line and no Save. A proposal stays through closing the panel and ends when the user leaves the row, like its topic.

### Not tied to a chunk yet

- **App and plugin names and branding.** Dealphabet and the plugin names are working names (2026-11-02). The app is Freeorbit (2026-11-03), on a space theme, renamed in chunk 19f. Each plugin gets its own name in that theme, and the ideas are in [naming.md](../research/naming.md#plugin-names). The identifier is `org.freeorbit.desktop`, the repo is `freeorbit/freeorbit` (2026-11-04), and Ken registered `freeorbit.org`. Still to choose: the plugin names (chunk 19g).
- **Unbuilt test data.** On 2026-11-03, 87 edge-case fixtures the Gmail spec names were not in the generator or its fixtures. Every profile and journey state is built. That is a match by name, so some cases may be tested under other names. They include `own-link-address`, `own-save-blanks`, `own-save-nothing-left`, `own-cancel`, and `update-note-cancel` for GM-31. The D12 Many and Single snapshots are unbuilt too. No chunk holds any of this, and Ken decides what to build.
- **Open source and community plugins.** What "mature enough to open source" means, and which license. How a community plugin is reviewed, signed, revoked, and sandboxed (the plugin API is the boundary a sandboxed format replaces). Whether a community plugin can ship its own assistant tools, and how they are constrained. APP-28 is the story, and the channel rules are in [decisions.md](decisions.md).
- **Community catalog.** A catalog of service guides others contribute, with some review before a link is shown. It depends on open source and a trust decision.
- **Sending a found link for review.** An explicit send of only the service name and the guide the user wrote waits until there is somewhere to review it. Until then GM-31 keeps the user's guide on this machine.
- **Theme import**, when it exists: file shape, where it is stored, how a bad file is refused, and whether one file holds both appearances. An imported theme uses the token names and adds no second way to style the app. APP-26 leaves it out.
- **Downlink: company data license.** The shipped company list starts from datarequests.org's database ([datenanfragen/data](https://github.com/datenanfragen/data)). Check its license and what attribution it asks for before any row is copied.
- **Downlink: legal reading.** The request, reminder, and complaint letters, and each law's deadline rule, need a careful reading against the law text and the regulators' guidance before they ship. The research is in [data-requests.md](../research/data-requests.md).
- **Downlink: the hand-over between plugins.** Uplink sends its services to Downlink only when the user approves (decided 2026-11-03). It needs an app story, and Step 3 decides how core passes the copy.
- **Downlink: deadlines while the app is closed.** The overview shows what is late when it opens (DR-01), but nothing tells the user while the app is closed. A calendar file per due date, a desktop notification from a background helper, or nothing more. A background helper is an app change, so it is Step 3 for the app.
- **Downlink: counting the month.** Whether a due date that falls on a weekend or a public holiday moves to the next working day, as the ICO says, and how the EU regulators count it. Part of the legal reading.
- **The estimate in GM-02.** It counts sender domains before the full scan, so it is not what GM-13 finds: 27 against 22 on the enumerated mailbox (2026-11-02). How wrong it may be waits until real archives measure it.

### Testing with real providers (deferred)

Ken decided on 2026-10-30 to finish the remaining Gmail stories first and come back to this. It needs a real account at each provider and his own Takeout, so only he can run it. Everything below passes on synthetic data and GreenMail today. Until it is done, these lines stay unverified for real use:

| Provider | What to try | Checks |
| --- | --- | --- |
| Proton Mail | Signup, then import the saved mail file, the vCard, and the iCal files | The signup page, the signup note, the three import buttons open the right pages, and Proton takes each file. Type its counts into the check. |
| Tuta | The same as Proton | The same. Whether Tuta imports an mbox at all, and on which plan. |
| Fastmail | Signup, an app password, connect, copy, count | `imap_host`, the app-password page, where Sent, Archive, Junk, and Trash land, and that counts match after a copy and after a retry. |
| Zoho Mail | The same as Fastmail | Which region's server a new account gets, whether the free plan allows IMAP, and the app-password page. |
| Mailfence | The same as Fastmail | The signup page (blocked on 2026-10-29), whether IMAP needs a paid plan, and whether it uses app passwords. |

Also with real data:

- **The catalog tool on a real Takeout.** Run `scan` on a real export (chunk 22) and tick services. Only Ken runs this, and the scan and grouping are so far tested on generated archives.
- **Takeout shape check.** Run the shape check on a real export (chunk 8). It confirms the folder layout, the label names, and that Spam, Trash, and the Category labels follow the folder rules.
- **A large mailbox.** Save the mail file and copy over IMAP from a multi-gigabyte archive, with a pause, a restart, and a resume.
- **Faults GreenMail cannot make.** A full mailbox, and a message the provider turns away, to see the real server's wording.
- **Messages with no Message-ID.** Whether a real export has any, since a retry could copy those twice.
- **The filters file.** Where a real Takeout puts Gmail's filters, and its name. The generator uses `Takeout/Mail/User Settings/Filters.xml`, and the reader accepts any XML under `Mail` with "filter" in its name.
- **SMTP servers.** `smtp_host` in `data/providers.toml` (on port 465) was written from memory on 2026-10-30, and the tab cannot change it yet. Check each against the provider's help.
- **Gmail over IMAP (GM-26).** Sign in to real Gmail with an app password. Check that the special-use folders come back as Sent, Spam, Trash, Drafts, Starred, and Important, that a message in several labels is one message, that the counts match the Takeout's, and that nothing in Gmail is marked read or moved. Gmail's `X-GM-LABELS` is not used; the folders are.
- **Gmail's wording.** The forwarding steps name Gmail's settings and options (Forwarding and POP/IMAP, "keep Gmail's copy in the Inbox", "delete Gmail's copy", "Disable forwarding") from memory. Check them in Gmail.

Each check that passes, or turns up a fix, is logged here with the date. The rows above replace the scattered "written from memory" lines once they are checked.
