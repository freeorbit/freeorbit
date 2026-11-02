# Build order

The order every area's stories are built in, chunk by chunk. An area is the app or one plugin. Its order is made at the end of its Step 3 and refreshed at each chunk start. Each chunk ends with every check passing, ships one or more whole stories, and leaves pieces the next chunks reuse. Story IDs are from [app stories](../app/user-stories.md) and each plugin's stories, such as [Gmail stories](../plugins/degoogle-gmail/user-stories.md). How to run the checks is in [development.md](development.md). To work on a chunk, read [Chunks](#chunks), its area, and its open questions, not the whole file.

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
3. Add the rows to [Chunks](#chunks) with the next free numbers and the area. Numbers name a chunk and are not always the build sequence: chunk 21 was built before 19. A row that goes ahead of a not-started chunk says so.
4. In the area's section under [Areas](#areas), add a short "Why this order" and a map. An app chunk the area needs is a node in its map.
5. Ask Ken once about the order, along with any app chunks it adds.
6. At each [chunk start](four-steps.md#chunk-start), put a new or changed story into a chunk or a new row, and ask in the same set of questions.

## Areas

Each area has a section here from its Step 1. Its Steps line says where Steps 1 to 3 stand, with the date and a link. Update it when a step starts or finishes. Step 4 is the [Chunks](#chunks) table.

### App

Steps: stories done 2026-10-29, APP-25 accepted 2026-10-30, APP-29 to APP-32 accepted 2026-10-30. [Frames](../design/frames/app) accepted 2026-10-29, the chunk 19, 19b, and 20 frames 2026-10-30, and the chunk 20b frames 2026-10-31. [Architecture](../app/architecture.md) done 2026-10-27.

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

Steps: stories accepted 2026-10-29. [Frames](../design/frames/degoogle-gmail) accepted 2026-10-30. [Architecture](../plugins/degoogle-gmail/architecture.md) done 2026-10-29. The [test-data spec](../plugins/degoogle-gmail/test-data.md) awaits review. The chunk 20d frames were accepted 2026-11-01. The chunk 20e frames were accepted 2026-11-01.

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
```

## Chunks

One row per chunk, with what it builds and where it stands. A done chunk says what it delivered. The detail is in [decisions.md](decisions.md) and the frames.

| Chunk | Stories | Area | What it builds | Likely new libraries | Status |
| --- | --- | --- | --- | --- | --- |
| 1. Skeleton | none | App | Workspaces, plugin API, core storage and permissions, empty Gmail plugin, generated bindings. | None | Done 2026-10-27 |
| 2. Shell and first run | APP-01, APP-02 | App | Core settings store and an app-state command. ui-kit: Button, Pill, PageHeader, InfoRow, Shell sidebar with the Activity box and the "Assistant off" note. Launch routing: first run, or the catalog. | None | Done 2026-10-28 |
| 3. Catalog and install | APP-03, APP-04 | App | ui-kit: list-detail split, selectable list row. The "what it will use" lines built from any manifest. Install records which optional AI tools were declined. Installed plugins appear in the sidebar. | None | Done 2026-10-28 |
| 4. Turn off, uninstall, delete data | APP-06, APP-07, APP-08 | App | ui-kit: confirm dialog with the consequence on it. Core: delete a plugin's folder and its keychain entries, which means core keeps a list of the keys a plugin set. | None | Done 2026-10-28 |
| 5. Journey state and plugin overview | APP-09, APP-10, APP-11 | App | Core: where each journey is (plugin, part, item), saved as the user moves. The resume offer at launch. ui-kit: overview block with status pill and "Suggested next". The Gmail overview with four blocks, all not started. | None | Done 2026-10-28 |
| 6. Settings basics | APP-18 (show the folder only), APP-19, APP-22 | App | The settings page layout. Advanced mode as an app-state flag that plugin UIs read (removed in chunk 21). "Read again" for the privacy promise. Appearance: Light or Dark, and one built-in accent, applied by swapping the shared color tokens so the shell and plugin UI follow. | None | Done 2026-10-28 |
| Test data process | none | App, Gmail | [test-data-process.md](test-data-process.md), `tools/testdata` with the first scenarios. The Gmail rules are reviewed. The Gmail spec awaits review. On 2026-10-29 the tool became the only writer, and each spec carries a date and a fingerprint the generator must match. | None | Done 2026-10-28 |
| 7. Choose a provider | GM-03, GM-04 | Gmail | The Prepare part page with its step list, the provider list as data with its snapshot date, and the saved pick. | None | Built 2026-10-28. Awaits review. |
| 8. Takeout archive and jobs | GM-01 and GM-02, reworded for Takeout, with GM-25 merged in | Gmail | Core job runner with checkpoints, pause on quit, and resume. Activity box and block progress fed by jobs. Header-only reading of the mbox. Synthetic Takeout generator (mbox with labels, vCard, iCal, folder layout, zip and tgz) with size profiles, the first fixtures, and the shape-check script. | Archive reading (zip, tgz) and mail header parsing | Built 2026-10-28 |
| 9. Scan | GM-13, APP-23 | Gmail | Accounts part page with the scan tab. The step help strip from APP-23, with hidden steps kept across restarts, added to the pages built so far. A second job type on the runner. One row per organization from headers. | None | Built 2026-10-29 |
| 10. Categories and order | GM-14, GM-15 | Gmail | Service files in `data/services/`. A catalog hit names the service and sets its category. On a miss, one clear kind suggests one, or the row stays Unsorted. A suggested order the user can change, with reorder mode and the category menu, kept in SQLite across plugin updates. | None | Built 2026-10-29 |
| 11. Checklist status | GM-17, GM-18, GM-27, GM-32 | Gmail | Status rows, counts, and filters, in bordered groups that collapse. A row can be marked with no guide. Add a service by name and remove it. Export to Markdown or CSV. | The dialog plugin is already in the app from chunk 8. This chunk adds the save permission. | Done 2026-10-29 |
| 12. Service guide | GM-16, GM-31, APP-24 | Gmail | Guide sections with paragraphs or steps, link buttons that open in the browser, and the scan facts. The user's own sections or note, with its editor, "Use our guide", and "Our guide was updated". The export gains the user's guides. | `tauri-plugin-opener`, for http and https links only | Built 2026-10-29 |
| 12b. Guide sources | APP-24, GM-16, GM-27, GM-29, GM-31 | App, Gmail | A guide's sources and checked date in the service file, the ui-kit list with its tip, sources on a proposal, kept only if the tool returned them, and sources kept with a saved guide, removable in the editor. Comes before the catalog tool. | None | Built 2026-11-02. The proposal panel is covered by tests and not yet seen in the running app. |
| 13. New mailbox setup | GM-06, GM-24 | Gmail | The setup step on Prepare: the provider's signup page, the address check, and the kept address with Change. | None | Built 2026-10-29 |
| 14. Guided move and the check | GM-07, GM-08, GM-09, GM-10 | Gmail | Move part page for providers the plugin cannot write to (Proton, Tuta): the mail, vCard, and iCal files saved where the user picks, with skip and exclude, as save jobs with pause and resume. Save targets in core. The check with a typed count. | None | Built 2026-10-30 |
| 14b. IMAP copy | GM-07, GM-10 | Gmail | The IMAP copy job per folder, with pause, resume, and a retry that adds only what is missing. The new mailbox password in the keychain and the user-entered host approval. The check reads the new side. GreenMail in Podman for tests. | IMAP client, TLS, and a fake mail server for tests | Built 2026-10-30 |
| 15. Forwarding and filters | GM-11, GM-12 | Gmail | Forwarding records each step the user says they did in Gmail and the copy choice. Filters are read from the archive, labels from the mail, and each row is marked recreate or ignore. | None | Built 2026-10-30 |
| 15b. Every window size | APP-25 | App | The window shrinks to 800 by 560, with one breakpoint at 1100 wide in the ui-kit tokens and `frame.css`. New ui-kit pieces `PartLayout` and `BlockGrid`. Every frame renders at both sizes, and `tools/design/check.mjs` finds anything past the window. | None | Built 2026-10-30 |
| 16. Notify contacts | GM-19, GM-20 | Gmail | Recipient picker, editable template, and send confirmation. One message each over SMTP, with per-person results and a retry of the failed. Proton and Tuta get copy buttons and "I sent it". | SMTP client | Built 2026-10-30 |
| 17. Monitor and retire | GM-21, GM-22, GM-23 | Gmail | Finish part page. The watch reads forwarded mail's headers over the Move copy's sign-in, or a newer Takeout where that mailbox cannot be read. An accepted proposal is a To do row. The backup is marked or skipped, Retire waits for it, and either choice finishes the journey. | None beyond chunk 14 | Built 2026-10-30 |
| 17b. Breeze restyle | None (a restyle, no story changes) | App | The look in the [design system](../design/design-system.md): classic KDE Breeze, Lucide icons, Noto Sans bundled, one layer of cards. Blue on neutral greys replaced the planned sage. The ui-kit gained `Icon`, `Status`, `GroupBox`, and `FormRow`. No backend change. | `lucide-react`, `@fontsource/noto-sans` | Built 2026-10-30. Reviewed 2026-10-31. |
| 18. Advanced doors | GM-26 | Gmail | Gmail over IMAP with an app password, read-only, using chunk 14b's client, as the mail source for the size, the scan, and the copy. An archive then adds only contacts, calendars, and filters. A shared `ConnectForm`. A provider that imports a mail file still needs a Takeout. | None beyond chunk 14 | Built 2026-10-30 |
| 19. Backup, restore, storage move | APP-18 (move), APP-21 | App | Encrypted backup archive and restore with migrations, from Settings and the first-run screen. Moving the data folder with jobs paused, and the pointer file that finds it. Split from updates on 2026-10-30. | `age` | Built 2026-10-30. Reviewed 2026-10-31. |
| 19b. Updates | APP-05, APP-20 | App | Signed updates from Settings, tested against a local signed feed. A plugin with a new permission line stays off until accepted. | `tauri-plugin-updater` | Built 2026-10-30. Reviewed 2026-10-31. |
| 19c. Release workflow | APP-27 | App | One step that builds, signs, and publishes a release with its feed. | None | Not started. Waits on the release host. |
| 20. AI setting and local runner | APP-12, APP-17 | App | The assistant setting, the default model, and connecting to an Ollama already on this computer. | `reqwest` | Built 2026-10-30. Reviewed 2026-10-31. |
| 20b. Model download | APP-13 | App | The app's vetted model list, downloading a llama.cpp server and a model with size, progress, resume, and cancel, seeing the runner answer, and removing a model. | `sha2` | Built 2026-10-31. Reviewed 2026-10-31. |
| 20c. Panel and plugin helper | APP-15, APP-16, APP-29, APP-30, APP-31 | App | The assistant button and shared panel, plugin instructions, chat with Ollama or a downloaded model, the runner's idle stop, in-memory conversations, the recommendation card, and the model picker. | None | Built 2026-10-31 |
| 20d. Gmail questions and drafts | GM-05, GM-28, GM-30 | Gmail | A plugin's tools as controls that add fixed data to a question, with the panel's topic and suggested prompts. Comparing the providers on screen, explaining a row, and a note draft in the message box with Back to the template. | None | Built 2026-11-01 |
| 20e. Guide proposals | APP-32, GM-29 | App, Gmail | Connecting the user's own tool server in Advanced. Formatted replies in the panel. A proposal of sections from the service name and its domains, stored only when the user saves it as their guide. The proposal does not mark the row done. | `rmcp` and a public suffix list crate, accepted 2026-11-01 | Built 2026-11-01 |
| 20f. Cloud models | APP-14 | App | The cloud opt-in, its confirmation, and API keys in the keychain. | None | Built 2026-11-02. Ken confirmed chat through OpenCode Go. |
| 21. Appearance customization | APP-26, APP-19 | App | A color scheme, density, font and text size, and corners, applied at once, with Reset to defaults. Each is a set of token values. Built before 19 and 20. It also removes the app-wide advanced toggle: Settings keeps an empty Advanced section, and Gmail shows its advanced options with the Advanced tag. | None | Built 2026-10-30 |

## Open questions

The one place for every question the app and its plugins have not settled: design, product, test data, and things to check. Do not treat one as a decision. When Ken answers, the answer goes in [decisions.md](decisions.md), and the item moves to Resolved below with the date. A question that blocks a chunk sits under that chunk. A question for an area with no chunks yet sits under "Not tied to a chunk yet", named for that area, until its Step 3.

### Chunk 6: settings and appearance

- **Accent values.** Chunk 17b settled Blue as the default and the Light values on Breeze greys (2026-10-30). The Sage, Violet, and Amber values are still a draft in `packages/ui-kit/src/tokens.css`, for correction.
- **Match this computer.** Left out on 2026-10-28. Settings offers Light and Dark only. It can come back as a third option on the same switch.

### Chunk 7: choose a provider

- **Review.** Chunk 7 was first built as a questionnaire. GM-03, GM-04, and GM-05 were revised on 2026-10-28 to a list of offerings and an explicit pick, and the page was rebuilt to match. The stories, flows, and the frames `gm-prepare` and `gm-prepare-ai` await review.
- **Test-data gaps.** The Gmail [test-data.md](../plugins/degoogle-gmail/test-data.md) was refreshed for the revised stories. Its proposed rules were accepted, except a `.test` new address on a synthetic provider. Its new gaps await review.
- **Provider copy.** The privacy and encryption lines in `plugins/degoogle-gmail/data/providers.toml` are draft copy. The free tiers and custom domains were rechecked on 2026-10-28, those two lines were not.

### Chunk 13: new mailbox setup

- **International domains.** A domain with accented or non-Latin letters is refused for now. Accepting it needs the `idna` crate, a new dependency.
- **Synthetic provider snapshots.** D12 Base is built in `tools/testdata` and used through the plugin's `*_with` calls. The app always shows the shipped list. Grows, Many, and Single wait for a GM-03 chunk. `setup-guide-missing` asserts only that the parser refuses it, until a story decides what the step shows.
- **Signup notes.** The per-provider line under "create the account" in `data/providers.toml` was written from memory on 2026-10-29. Check each against the provider's signup page.
- **Mailfence signup page.** The Mailfence site blocked the check on 2026-10-29, so its setup button opens the home page. Confirm the signup address and set `signup` in `data/providers.toml`.

### Chunks 14 and 14b: move

- **Proton and Tuta import steps.** The frames name Proton's import page, contacts, and calendar in general terms. The exact pages, and whether each takes an mbox, a vCard, and an iCal file, are checked against Proton's and Tuta's help before the step text and links ship. The step buttons open each provider's app (`mail_import`, `contacts_import`, `calendar_import` in `data/providers.toml`), not a checked import page.
- **IMAP servers and limits.** `imap_host` and `app_password_page` in `data/providers.toml` were written from memory on 2026-10-30. Check each against the provider's help, which plans allow IMAP, and each plan's IMAP and SMTP limits.
- **Folder list for the test data.** D05's folder rule was decided on 2026-10-30. The generator's mail has only Inbox and four user labels, so Spam, Trash, and the flags are not exercised yet. The next refresh that touches GM-07 can bring D05 in line.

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
- **Real models and tools for proposals.** Chunk 20e ran against a stub model and a stub tool server. Whether a real model returns the JSON a proposal needs, and whether Ollama and the llama.cpp runner both take `response_format`, is not tested. Nor is a real tool server, such as Playwright over MCP.
- **A model per task.** Using local for one control and cloud for another, on its own, is not designed (2026-11-02). A plugin uses one model until the user changes it. It waits for a real need.
- **20e assumptions, for correction.** No sign-in token for the tool server. When the tool fails, the panel says so and no model is asked. A reply that cannot be read as a proposal shows an error line and no Save. A proposal stays through closing the panel and ends when the user leaves the row, like its topic.

### Chunk 21: appearance customization

- **Frames.** APP-26 is written (2026-10-30) and has no frame yet. Its Settings frames are drawn at the start of chunk 21.

### Not tied to a chunk yet

- **App and plugin names and branding.** Dealphabet and the plugin names are working names (2026-11-02). The final names and branding come from [the vision](../app/vision.md), after research. Ken will ask for the research when it is time.
- **Older GM-31 fixtures.** `own-link-address`, `own-save-blanks`, `own-save-nothing-left`, `own-cancel`, and `update-note-cancel` are in the test-data spec and not built. No chunk holds them.
- **Security tools.** A secret scan, such as `gitleaks`, and fuzzing the mbox and archive parsers, such as `cargo-fuzz`. Each is a new tool, so Ken decides, after the first full pass on the new rubric.
- **The catalog tool.** `tools/catalog` is planned in [catalog-tool.md](../plugins/degoogle-gmail/catalog-tool.md) and not built. Its small real test passed on 2026-11-02. No chunk holds it yet.
- **Open source and community plugins.** What "mature enough to open source" means, and which license. How a community plugin is reviewed, signed, revoked, and sandboxed (the plugin API is the boundary a sandboxed format replaces). Whether a community plugin can ship its own assistant tools, and how they are constrained. APP-28 is the story, and the channel rules are in [decisions.md](decisions.md).
- **Community catalog.** A catalog of service guides others contribute, with some review before a link is shown. It depends on open source and a trust decision.
- **Sending a found link for review.** An explicit send of only the service name and the guide the user wrote waits until there is somewhere to review it. Until then GM-31 keeps the user's guide on this machine.
- **Theme import**, when it exists: file shape, where it is stored, how a bad file is refused, and whether one file holds both appearances. An imported theme uses the token names and adds no second way to style the app. APP-26 leaves it out.
- **The estimate in GM-02.** It is a quick pass over the headers before the full scan, counting what GM-13 would. How wrong it may be waits until real archives measure it.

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
