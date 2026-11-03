# Build order

The order every area's stories are built in, chunk by chunk. An area is the app or one plugin. Its order is made at the end of its Step 3 and refreshed at each chunk start. Each chunk ends with every check passing, ships one or more whole stories, and leaves pieces the next chunks reuse. Story IDs are from [app stories](../app/user-stories.md) and each plugin's stories, such as [Gmail stories](../plugins/degoogle-gmail/user-stories.md). How to run the checks is in [development.md](development.md). To work on a chunk, read [Chunks](#chunks), its area, and its open questions, not the whole file. Finished chunks are in [chunks-done.md](chunks-done.md).

## How a build order is made

- **Shared before specific.** App pieces come before the plugins that need them. Every plugin needs the shell, the catalog, and the plugin lifecycle, and they produce the first ui-kit pieces.
- **A service is built with its first user.** A shared service arrives with the first story that needs it, not in a chunk of its own.
- **Fewest outside dependencies first.** A part that needs only local data comes before one that needs the network, an account, or a new library.
- **Whole stories.** A chunk ships whole stories, and leaves pieces the next chunks reuse.
- **Opt-in extras last.** Every story works with AI off, so the opt-in and a plugin's AI tools come after its journey is complete.
- **A new library is asked about at the start of its chunk**, as the rules require. The chunk lists the ones it is likely to need.
- **Test data with the chunk.** Each chunk adds the synthetic data its stories need, in `tools/testdata`: scenarios for new journey points, generator support for the spec's datasets, and fixtures the generator writes for edge cases. Tests and the app use that output. The process is in [test-data-process.md](test-data-process.md). Real personal data is never used.

## Making or updating an area's order

1. At the end of the area's Step 3, list its stories and what each needs: app pieces, libraries, the network, and other stories. An app piece that does not exist yet is an app story, and gets an app chunk.
2. Group whole stories into chunks, and order them by the rules above.
3. Add the rows to [Chunks](#chunks) with the area and the next free numbers, counting those in [chunks-done.md](chunks-done.md). Numbers name a chunk and are not always the build sequence: chunk 21 was built before 19. A row that goes ahead of a not-started chunk says so.
4. In the area's section under [Areas](#areas), add a short "Why this order" and a map. An app chunk the area needs is a node in its map.
5. Ask Ken once about the order, along with any app chunks it adds.
6. At each [chunk start](four-steps.md#chunk-start), put a new or changed story into a chunk or a new row, and ask in the same set of questions.

## Areas

Each area has a section here from its Step 1. Its Steps line says where Steps 1 to 3 stand, with the date and a link. Update it when a step starts or finishes. Step 4 is [Chunks](#chunks), and then [chunks-done.md](chunks-done.md).

### App

Steps: stories done 2026-10-29, APP-25 accepted 2026-10-30, APP-29 to APP-32 accepted 2026-10-30. [Frames](../design/frames/app) accepted 2026-10-29, the chunk 19, 19b, and 20 frames 2026-10-30, and the chunk 20b frames 2026-10-31. [Architecture](../app/architecture.md) done 2026-10-27. APP-32 and APP-33, and the chunk 25 frames, accepted 2026-11-03.

Why this order: the shell, the catalog, and the plugin lifecycle come first because every plugin stands on them. Appearance came with the settings page in chunk 6, not in a later chunk that redraws every screen, since plugin screens use the shared color tokens. Chunks 15b and 17b apply to every screen built so far, so they depend on no one chunk. Chunks 20 to 20f come after a plugin's journey is complete, and are on that plugin's map. They run in order of outside dependencies: what is on this computer, then downloads, then the panel, then the cloud.

```mermaid
flowchart TD
  c1[1 Skeleton] --> c2[2 Shell and first run]
  c2 --> c3[3 Catalog and install]
  c3 --> c4[4 Turn off, uninstall, delete data]
  c3 --> c5[5 Journey state and plugin overview]
  c5 --> c6[6 Settings basics]
  c4 --> c19[19 Backup, restore, storage move]
  c4 --> c19b[19b Updates]
  c19b --> c19c[19c Release workflow]
  c6 --> c21[21 Appearance customization]
```

### De-Google Gmail

Steps: stories accepted 2026-10-29. [Frames](../design/frames/degoogle-gmail) accepted 2026-10-30. [Architecture](../plugins/degoogle-gmail/architecture.md) done 2026-10-29. The [test-data spec](../plugins/degoogle-gmail/test-data.md) was accepted 2026-11-02. The chunk 20d frames were accepted 2026-11-01. The chunk 20e frames were accepted 2026-11-01. GM-29 and `gm-ai-tool-ask` accepted 2026-11-03.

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

## Chunks

What is left to build or check, by where it stands. A finished chunk moves to [chunks-done.md](chunks-done.md), with what it delivered. The detail is in [decisions.md](decisions.md) and the frames.

Status is one of the words below, and `pnpm doc:check` holds a row to its group. A chunk is In progress from its chunk start. It is Waiting when it is built and something about the chunk itself is left to check, named in Detail. It is Done when nothing is. A check that waits on real providers stays under [Open questions](#open-questions), and does not hold a chunk at Waiting.

### In progress

None.

### Waiting

| Chunk | Stories | Area | What it builds | Likely new libraries | Status | Detail |
| --- | --- | --- | --- | --- | --- | --- |
| 25. Tools per plugin | APP-32, APP-33, GM-29 | App, Gmail | Several tool servers in Settings. A plugin declares what it can use, the app matches each line to a tool, and each plugin has Ask each time, Allow, or Off. Find and Check become fixed steps: one search, then up to 3 pages. The model still calls nothing. | None | Waiting | Built 2026-11-03. Reviewed 2026-11-03. Waits on a ready-made search server being chosen. |

### Not started

| Chunk | Stories | Area | What it builds | Likely new libraries | Status | Detail |
| --- | --- | --- | --- | --- | --- | --- |
| 19c. Release workflow | APP-27 | App | One step that builds, signs, and publishes a release with its feed. | None | Not started | Waits on the release host. |

## Open questions

The one place for every question the app and its plugins have not settled: design, product, test data, and things to check. Do not treat one as a decision. When Ken answers, the answer goes in [decisions.md](decisions.md), and the item moves to Resolved below with the date. A question that blocks a chunk sits under that chunk. A question for an area with no chunks yet sits under "Not tied to a chunk yet", named for that area, until its Step 3.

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

- **Domain and signing key.** The update address is on a domain Ken owns (decided 2026-10-30). Which domain, and what serves the files behind it, is still needed for 19c. Ken generates the app key and keeps it outside the repo. 19c sets `UPDATE_ADDRESS` and `UPDATE_PUBLIC_KEY` in `apps/desktop/src-tauri/src/commands/update.rs`, and turns on `createUpdaterArtifacts` in `tauri.conf.json`. Until then the app says it cannot update itself yet.
- **A real AppImage.** 19b replaced a stand-in file through the updater, with a signed payload. A real AppImage update and its restart wait for a first release, as does the Windows installer path.

### Chunk 20 to 20f: AI

- **Windows runner and a card that can hold the model.** The Linux build ran here on the processor, since the VM's card is too small. The Windows build and running on a graphics card are not tested.
- **Low disk space.** A full disk stops a download with a plain save error. The app does not check the space first.
- **Your own model file.** The runner is answered (an Ollama already on the computer, or a downloaded llama.cpp server). Bringing your own model file depends on which formats the runner is set up for.
- **What the assistant may see** beyond 20d. Chunk 20d shows only what a pressed control adds (decided 2026-11-01). Checklist-wide questions and message contents stay undecided.
- **Real models.** Chunk 20d ran against a stub model. How well a real model compares, explains, and keeps both addresses in a draft is not tested.
- **Real models and tools for proposals.** Run with `llama3.2` on Ollama 0.40.11 on 2026-11-02 and 2026-11-03. Ollama takes `response_format`, and with both tools 2 of 3 runs gave a proposal. The model cited no source in those runs, and one reply could not be read. The llama.cpp runner is not tested, and it and Ollama have no retry without JSON mode. A cloud service does, after a 400.
- **Real page text for proposals.** Tested on 2026-11-03 with a throwaway server of our own that searches DuckDuckGo and reads the top 3 pages, as chunk 25's steps would, with `llama3.2` on Ollama. With real page text, PayPal's guide matched PayPal's help page, its source passed the rules, and no link was marked. Spotify's steps were plausible, with no source. Amazon's came back as broken steps with stray JSON, and Save was still offered. LinkedIn had no answer after 22 seconds. So the design holds, and the quality depends on the model and the pages. Chunk 25 refuses a reply with broken steps.
- **A ready-made search server.** Our test server is not something to ship or recommend. `searxng-mcp-server` looks closest among those found, and it is a small third-party project that nobody here has reviewed. Pick one before chunk 25's docs tell a user what to run.
- **mcp-searxng in Podman.** Tested on 2026-11-03: `isokoliuk/mcp-searxng:2.9.0` over `searxng/searxng:2026.11.1-10db664f1`, in one pod on 127.0.0.1, with JSON turned on in SearXNG. The app connected and found 4 tools. Read a web page matched `web_url_read` by itself. Search the web asked for a pick, as `searxng_search_suggestions` also says search, and worked once `searxng_web_search` was chosen. Searches for Spotify, PayPal, LinkedIn, and Amazon put the service's own help page first. Three of the four replies have a Google thumbnail address among their first 3 addresses, so it takes one of the 3 page reads, and the server cannot leave thumbnails out. In the app, Find on Spotify with `llama3.2` on Ken's Ollama asked before the search and before the reads, then gave a proposal in about 10 seconds. Its reads were the help page, a Brave thumbnail, and a YouTube video. The proposal cited the help page, but held one step of the page's several, a link to the support home, and the source label "Page title". So the server works for chunk 25, and the guide's quality still depends on the model. The app now passes over picture and video addresses when it picks the pages to read. Run again, Spotify's 3 reads were the help page, a community article, and the account page. Three Finds then gave an unreadable reply, one step, and 7 steps close to the help page, with the model's own numbers before the app's.
- **A model per task.** Using local for one control and cloud for another, on its own, is not designed (2026-11-02). A plugin uses one model until the user changes it. It waits for a real need.
- **20e assumptions, for correction.** No sign-in token for the tool server. When the tool fails, the panel says so and no model is asked. A reply that cannot be read as a proposal shows an error line and no Save. A proposal stays through closing the panel and ends when the user leaves the row, like its topic.

### Not tied to a chunk yet

- **App and plugin names and branding.** Dealphabet and the plugin names are working names (2026-11-02). The final names and branding come from [the vision](../app/vision.md), after research. Ken will ask for the research when it is time.
- **Unbuilt test data.** On 2026-11-03, 87 edge-case fixtures the Gmail spec names were not in the generator or its fixtures. Every profile and journey state is built. That is a match by name, so some cases may be tested under other names. They include `own-link-address`, `own-save-blanks`, `own-save-nothing-left`, `own-cancel`, and `update-note-cancel` for GM-31. The D12 Many and Single snapshots are unbuilt too. No chunk holds any of this, and Ken decides what to build.
- **Open source and community plugins.** What "mature enough to open source" means, and which license. How a community plugin is reviewed, signed, revoked, and sandboxed (the plugin API is the boundary a sandboxed format replaces). Whether a community plugin can ship its own assistant tools, and how they are constrained. APP-28 is the story, and the channel rules are in [decisions.md](decisions.md).
- **Community catalog.** A catalog of service guides others contribute, with some review before a link is shown. It depends on open source and a trust decision.
- **Sending a found link for review.** An explicit send of only the service name and the guide the user wrote waits until there is somewhere to review it. Until then GM-31 keeps the user's guide on this machine.
- **Theme import**, when it exists: file shape, where it is stored, how a bad file is refused, and whether one file holds both appearances. An imported theme uses the token names and adds no second way to style the app. APP-26 leaves it out.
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

## Resolved

Settled. Kept so the reason behind a chunk is not lost. The decision itself is in [decisions.md](decisions.md).

- **Tech stack and data (Step 3).** Answered 2026-10-27 in [architecture.md](../app/architecture.md): Tauri 2, Rust, React with TypeScript; built-in plugins behind the plugin API with a manifest the user approves; SQLite per plugin; an encrypted backup archive; the Tauri updater with signed releases.
- **Privacy.** Answered 2026-10-27: no telemetry and no opt-in crash reports. A backup holds settings and plugin data, encrypted with a passphrase the app does not keep, and never credentials.
- **How the plugin reaches Gmail.** Answered 2026-10-27: a Takeout archive on the everyday path, IMAP with an app password in advanced mode, no Gmail API.
- **How the plugin writes to the new provider.** Answered 2026-10-27: IMAP where the provider allows it, the provider's importer for Proton, Tuta, and plans without IMAP, and vCard and iCal files for contacts and calendars.
- **Where the guides come from.** Answered 2026-10-27 and 2026-10-28: a small catalog ships with the plugin and updates with it (APP-05). An unknown service shows an honest gap and can still be marked.
- **Takeout wording.** Accepted 2026-10-28: GM-01 is bringing in a Takeout archive, GM-25 is merged into it, and GM-02 and GM-21 say the archive is a snapshot.
- **Appearance storage (chunk 6).** `appearance` and `accent` are rows in the settings table and apply by swapping the variables in `tokens.css`. The Appearance group sits in Settings, with no light duplicate of the other frames.
- **Changing the email for the user.** The default is no: the user follows the guide and the plugin records the status. Automating it would mean storing credentials or driving a browser on banks and shops, a different product with a different risk. If it is ever in scope, it is opt-in per service.
- **Monitoring and deleting Gmail.** Monitoring watches the new mailbox at launch and while the app is open, not as a background service, for as long as the user chooses. "Delete the mailbox" guides the user to Google's own page and calls no delete API.
- **Takeout shape check.** Decided 2026-10-28: a script Ken runs on his own export prints the layout, names, counts, header names, encodings, and line endings, never a header value. Running it is in the real-provider testing above.
- **A fake new mailbox and the test keychain (chunk 14b).** Answered 2026-10-30: GreenMail in a Podman container, and any data folder other than the real one uses a separate keychain service name. GreenMail cannot fill a quota or turn away one message, so those paths are tested only through their messages.
- **Own domain with advanced mode off.** Accepted 2026-10-29.
- **Advanced mode sentence (chunk 6).** Resolved 2026-10-30: the toggle is gone (APP-19), so the settings frames drop it in chunk 21.
- **Overview grouping.** Answered 2026-10-30: the overview keeps four blocks, Prepare, Move, Accounts, and Finish.
- **Design questions, 2026-10-30.** The accent is blue on neutral Breeze greys, frames are checked against Dolphin and System Settings, and APP-26 scopes the later appearance choices.
- **The scan.** Accepted 2026-10-28. GM-13 finds an organization from headers, and GM-32 adds a service by name. The scan was built in chunk 9 on 2026-10-29. Adding a service by name was built in chunk 11 on 2026-10-29. Ken accepted `gm-accounts-scan` on 2026-10-29.
- **Accounts help.** Accepted 2026-10-28. GM-13, GM-14, GM-15, GM-16, GM-27, GM-28, GM-29, and GM-31 were revised, and the Accounts frames were drawn and accepted. Step help then became an app piece (APP-23) used on every Gmail step. Ken accepted that wording and the redrawn overview, Prepare, Move, and Finish frames the same day.
- **Categorization and guides.** Ken accepted the Step 1 wording on 2026-10-29. Ken accepted the redrawn Accounts frames the same day. The architecture and the chunk 10, 11, 12, and 20 rows were brought in line with that wording the same day. Ken accepted the test-data refresh's proposed rules the same day. Chunk 10 and chunk 11 were built the same day.
- **Reorder and change category.** GM-14 and GM-15 let the user move a service and reorder, but no frame showed how. Ken chose a reorder mode from the list toolbar and a category menu from the "Change category" link on 2026-10-29. Ken accepted `gm-accounts-reorder` the same day, and chunk 10 was built to it.
- **Chunk 11.** Built 2026-10-29. Ken answered GM-32 and GM-27 that day ([decisions](decisions.md)) and accepted the bordered groups, the add link, `gm-accounts-added`, and `gm-confirm-remove-service`. The other Accounts lists were redrawn to match. An added service shows "You added this. There is no mail behind it." where the scan facts go. The facts box and the guide for scanned services are chunk 12.
- **Chunk 12.** Ken answered the guide drift on 2026-10-29 ([decisions](decisions.md)): steps in a section, a count on a collapsed section, View in place, the kinds on the facts line, the opener, and the storage and export choices. `gm-accounts-edit-guide` was drawn that day, and Ken accepted it the same day. He also chose a line under the user's own sections that says the guide is theirs, and `gm-accounts-own-guide` was redrawn with it.
- **Chunk 13.** Ken chose to draw the setup frames before building, and to save the guide and the address only ([decisions](decisions.md)). The password, the user-entered host approval, the fake mail server, and the keychain rule wait until chunk 14. `gm-prepare-setup`, `gm-prepare-setup-refused`, and `gm-prepare-own-domain` were redrawn, and Ken accepted them on 2026-10-29.
- **Chunk 14.** The chunk-start check found that `gm-move` showed an IMAP copy to Proton, which the architecture guides to Proton's own import, and that the folder choice, the guided import, contacts, calendar, and the check had no frame. Ken split the chunk on 2026-10-29: 14 is the guided path and the check, with no new libraries, and 14b is the IMAP copy. The frames were drawn first, and accepted on 2026-10-30. For a provider the plugin cannot read, the user types the new-side count ([decisions](decisions.md)).
- **Ollama and tools.** Checked 2026-11-01 at the 20e start: Ollama's [tool calling docs](https://docs.ollama.com/capabilities/tool-calling) show the client running the tool. So the app is the caller.
- **Chunk 21 frames.** `app-settings` and `app-settings-custom` show APP-26, and on 2026-11-02 the app offered every choice they show.
- **Chunk 7.** Ken moved it to Done on 2026-11-02. `gm-prepare` still differs from the app: its help strip sits under the title, where the app follows the decision and puts it first, its rows have borders, and its button sits in a fixed footer.
- **The Gmail test-data spec.** Ken accepted it on 2026-11-02. Its Gaps section keeps what the stories do not say yet.
- **Security tools.** Ken added `gitleaks` and `cargo-fuzz` on 2026-11-02. The work is chunk 23.
- **Accent values.** Ken accepted the Sage, Violet, and Amber values on 2026-11-03.
- **Match this computer.** Ken decided on 2026-11-03 not to add it. Settings offers Light and Dark only.
- **Tools per plugin (chunk 25).** Ken accepted the stories, the frames, and the defaults on 2026-11-03: see [decisions.md](decisions.md).
