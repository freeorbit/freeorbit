# Uplink architecture

Step 3 for the plugin. It follows the [app architecture](../../app/architecture.md) and the [project structure](../../app/project-structure.md). The code lives in `plugins/uplink/`. Story IDs are from [user-stories.md](user-stories.md).

A library named here is a candidate. It is still asked about before it is added in Step 4. Provider limits are from the [landscape snapshot](../../research/landscape.md) and are rechecked before they become product copy.

## Reaching Gmail

The first build does not use the Gmail API or Google sign-in. There is no Google security assessment, and the plugin never holds a Google token.

| Route | Who | What it gives | Stories |
| --- | --- | --- | --- |
| Takeout archive | Everyday path | Mail as mbox, with Gmail labels in each message. Contacts as vCard. Calendars as iCal. The plugin holds no Google credential. | GM-01, GM-02, GM-07 to GM-10, GM-13 |
| IMAP with an app password | Power user, an option marked Advanced | A live, read-only view of the mailbox.<br>• While connected, it is the mail source<br>• It feeds the job size, scan, and copy, in place of an archive<br>• No contacts or calendars | GM-26 |

- The Takeout path is read-only by nature: the plugin reads a file the user downloaded. The read is the `takeout-read` job. Core keeps the path. The plugin sees the file name, the size, and a read-only handle.
- A Takeout comes as several files, and the user chooses each (D-GM-149). The plugin notes what each holds, peeking at a `.zip`'s names; a `.tgz` is known once read.
  - Mail comes from one export (D-GM-151). Another export's mail is refused before the read, and asks to replace the mail after it, until Accounts' scan (D-GM-165).
  - A file added after the read is read alone, and its counts added (D-GM-152). A replacement reads every file again, and changes nothing until it is whole (GM-01.16).
- IMAP opens folders read-only. The app password is in the keychain and is never shown again.
- The server is one the user types, filled in with `imap.gmail.com`, and approved like the new mailbox's (the manifest's `gmail-imap` line is `user_entered`). Decided 2026-10-30.
- The read (`gmail-imap-read`, in `gmail_imap/mod.rs`) lists every folder and fetches each message's Message-ID, flags, size, and sender with PEEK.
  - A folder is a label: `INBOX` is Inbox, the special-use or `[Gmail]/` folders are Sent, Spam, Trash, Drafts, Starred, and Important, All Mail is no label, and any other folder is a label of that name.
  - One entry per Message-ID, so a message in three folders is one message with three labels, in the same form as the archive's `X-Gmail-Labels`.
  - It saves the same summary and folder sets as the archive read, and each message's labels for the copy.
- The scan and the copy each visit every distinct message once, in folder order, from their own read-only Gmail session. The copy writes to the new mailbox from a second session.
- Connecting forgets an earlier archive's mail. An archive brought in while Gmail is connected adds only contacts, calendars, and filters (`extra_archive`). Disconnecting forgets the password and keeps what was read, scanned, or copied. An archive brought in after a disconnect becomes the mail source again.
- Disconnecting forgets the app password, or the path to the archive, and keeps Gmail unchanged.

A Takeout archive is a snapshot. Mail that arrives after the export is not in it. The monitor phase covers that from the new mailbox (below).

## Writing to the new provider

The new mailbox is the second account in the manifest, marked read-write. Its password or app password is in the keychain.

| Provider | Mail | Contacts and calendar | Notify (GM-20) |
| --- | --- | --- | --- |
| Fastmail | IMAP copy by the plugin | vCard and iCal files the user imports | SMTP from the new address |
| Zoho Mail | IMAP copy where the plan allows IMAP. Otherwise guided to Zoho's importer. | Files the user imports | SMTP where the plan allows it |
| Mailfence | IMAP copy where the plan allows IMAP. Otherwise guided. | Files the user imports | SMTP where the plan allows it |
| Proton Mail | Guided to Proton's own import tool, using the Takeout mbox | Files the user imports | Guided: the plugin prepares the message and the recipient list, and the user sends it |
| Tuta | Guided to Tuta's own import, using the Takeout mbox | Files the user imports | Guided, as for Proton |
| Another IMAP provider | IMAP copy | Files the user imports | SMTP |

- An IMAP copy is a job with a checkpoint per folder and per message. A failed folder is retried on its own. Gmail is never changed (GM-07).
- When the user is guided to the provider's importer, the step shows the instructions and records when the user says it is done. The check step (GM-10) still compares counts where the new mailbox can be read.
- Contacts and calendars are always files. The plugin writes the vCard and iCal files from the archive, with the user's exclusions, and the user imports them at the new provider (GM-08, GM-09). CardDAV and CalDAV writes are not in the first build.
- The guided path (chunk 14) saves three things to save targets, each as a job: one mbox with the ticked folders, one vCard file, and one iCal file per ticked calendar.
  - The mail save copies whole messages byte for byte in pieces, so a message of any size is kept and only its headers are held.
  - It checkpoints every 64 messages, and on resume trims the file to the last checkpoint.
  - A message stays in the mbox while any of its folders is ticked.
  - The archive read records the messages per set of folders and each calendar's event count, so the lists show before anything is saved.
- Folders come from `X-Gmail-Labels`. Important, Starred, Unread, Opened, All Mail, and the Category labels are flags, not folders. A message with no folder label is Archived. Spam and Trash start unticked.
- The check (GM-10) counts the Gmail side from what was saved. For a provider the plugin cannot read, the user types the provider's count. A difference stays open until it is the same or accepted.

## Forwarding and filters

- Forwarding (GM-11) is set in Gmail's own settings. The plugin guides the steps and records the choice. It does not write to Gmail.
- **Labels** come from the mbox: every folder from `X-Gmail-Labels` that is not one of Gmail's own.
- **Filters** come from an XML file under the archive's `Mail` folder with "filter" in its name, read during the Takeout read with quick-xml. Without one, the step tells the user where to read them in Gmail (GM-12).
- **Marks** are kept per filter (by its lines) and per label (by name). A new archive clears them.
- Forwarding stores only what the user says they did: added, confirmed, on, and whether Gmail keeps a copy. "I turned it off" clears it.

## Telling contacts

- The Takeout read keeps each contact's name and email addresses (from the "All Contacts" file when there is one) and the user's own Gmail address (the most common Delivered-To, then To). They stay on this computer.
- The template fills in both addresses. The user's picks and edits are kept until they send.
- Where the provider takes IMAP, the send is a job: one message to each person over SMTP with lettre, from the new address, signed in with the same app password as the copy.
  - The SMTP server is the provider's (`smtp_host`), approved when the user confirms the send.
  - A per-person result is kept, and a retry sends only to those who failed. A dropped connection fails the rest without trying them.
- Elsewhere (Proton, Tuta) the step copies the addresses for Bcc, the subject, and the message to the clipboard, and "I sent it" records those people as told. Only the address and the name are kept, never the message.

## Scan and checklist

- The scan (GM-13) reads headers only, from the mbox, or over IMAP in advanced mode. Message bodies are not read or stored.
  - **Read:** who wrote, who the user wrote to, subject, date, list headers, and Gmail's category labels.
  - **Grouped** by the organization's domain. A bulk platform is not the row when the headers name the organization.
  - **Shown:** the count, the years, the kinds, and the category. Not domains, addresses, subjects, or bodies.
  - **Added by name** (GM-32): a service starts Unsorted, with no domains or addresses, and says there is no mail behind it.
- A catalog hit on a domain or a service address names the service, attaches its guide, and sets its category (GM-14). Domains live only in the catalog.
- On a miss, the first kind that maps suggests a category (D-GM-186). A government domain ending, such as `.gov` or `.gov.au`, suggests Government. None of these leaves the service Unsorted.

  | Kind, first that applies | Suggests |
  | --- | --- |
  | Statement or invoice | Finance |
  | Subscription | Subscriptions |
  | Receipt, order, or shipping | Shopping |
  | List headers | Newsletters |
  | Sign-up, welcome, verify, password or security, mail the user sent, repetition | Nothing |

- Social, Work, and Health come from the catalog, the user, or the assistant's suggestion (GM-42).
- A category the user sets wins, including over a later plugin update.
- **Where a category came from** is worked out on each read, never stored: the user's move, then the assistant's suggestion, then the catalog, then the kind rule (GM-14.10). The page shows it as a row icon (D-DS-151).
- **The importance score** (GM-15, D-GM-187) is worked out on each read in `services/importance.rs`, from the scan facts and today's date, never stored.
  - It adds the points GM-15.6 and GM-15.7 list, and returns the reasons the row shows, such as "Bills · account · active".
  - Writing to a team address is a kind of its own, `wrote-team`, set by the scan when a mail the user sent went to a role address such as `support@` (D-GM-201). An older scan has it only after a rescan.
  - The assistant's yes to "an account there" counts as an account kind (GM-15.9).
  - Within a category the order is the user's place, then the score, then the message count, then the name.
- The categories go Finance, Government, Health, Subscriptions, Social, Work, Shopping, Newsletters, Unsorted, labeled as a suggestion. The user can reorder.
- **One organization, one row** (GM-43, D-GM-202). After a finished scan, `store::merge_parts` merges two rows when their names, blind to capitals of any script, and domain labels match and only the ending differs.
  - It reads the shown rows once, groups them in Rust, and writes only the pointers that change: 0.53 s at 100,000 stored organizations, debug build, 2026-11-27 (PERF-084).
  - Migration 0006 merges a store scanned before CH-41 by the rule in SQL, ASCII capitals only, until its next finished scan.
  - Both rows stay; each part points at the lead in `service.merged_into_id`, and the checklist read folds the parts into one merged row: counts add, the days span both, the kinds and hosts join.
  - The lead is a row our catalog knows, so a stranger's lookalike never gives the merged row its key (SEC-112); then the part with more mail; on equal mail the one whose first mail came first, then the key (D-GM-206).
  - The merged row keeps the newer unsubscribe link, and marks a part's link off the lead's site (SEC-112).
  - A part is not on the checklist by itself, so every command names the lead.
  - What the user sets on the merged row, a status, a category, or a guide on a built-in task, is written to every part as it is set, so a split copies nothing. A task added there stays the lead's, so nothing is doubled (D-GM-194, D-GM-204).
  - A split clears the pointer and marks every part kept apart, so a rescan, a cleared scan, or an update never merges them again.
- The checklist, statuses, the user's category moves, the user's own guide, and dismissed proposals are rows in the plugin's SQLite file. They survive pause, restart, update, and backup (GM-17, GM-18, GM-31). The shipped catalog is not in that file.
- The open service shows the message count, the earliest and latest date, the kinds, and the domains and service addresses seen in this archive, on one line. Past the first domain they sit behind "+N". It does not list every address in the catalog, and it does not show subjects or bodies.
- The estimate in GM-02 comes from a quick pass over the headers before the full scan.

## Service catalog and guide

The guide is an app piece (APP-24). The app draws it. The plugin supplies the sections. It is separate from the step help strip (APP-23).

The catalog ships with the plugin, in `plugins/uplink/data/services/`, one TOML file per service. An unknown service shows the honest gap the story already specifies (GM-16).

- **A file** names the service, the domains and service addresses it matches, one category, and ordered sections.
- **A section** has a heading and either `text`, a paragraph, or `steps`, a list of strings shown numbered.
- **Link buttons.** A section may have none or several. Each is a label and an `http` or `https` address.
- **Sources.** A file with a guide lists its sources, each a label and a web address, and the date they were checked.
- **Tasks** (chunk 34, GM-16). The top-level sections, sources, and date are the Change email task. `[[task]]` tables hold Other emails, Unsubscribe, and Delete account, each with its own sections, sources, and date, or `covered = false` when the pages do not cover it. A task with neither has no guide yet.
- **The suggestion** (GM-34). `suggested` names a task and `help` the service's help page, for a task not covered. A named task that is never suggested is read and left out, so the suggestion falls back to the category: Newsletters and Shopping Unsubscribe, Unsorted none, the rest Change email.

The service detail command returns the tabs in order, the tab that opens first, and the help page. Each tab holds:

- what our guide holds for it, and our sections, sources, and date when it is covered,
- the user's own guide on it, if any,
- and whether our guide on it was updated since they saved theirs.

The facts line comes with the row, as before. The row also carries its suggested task, which the checklist tags while the row is to do.

The UI draws the tabs with the ui-kit `GuideTabs` and each tab's sections with `Guide`. Every tab stays mounted while the service is open, so a collapse stays across a tab switch. A link button opens its address in the system browser through `tauri-plugin-opener`. The app's capability allows `http` and `https` only, and the plugin UI checks the scheme too.

The user's own guide (GM-31) is stored in the plugin's SQLite file, not in those TOML files. It is one row per checklist row and tab in `own_guide`:

- the row key and the tab,
- either the sections as JSON (the same shape, including their buttons) or one pasted note,
- and a fingerprint of the shipped sections at the time they saved.

| Action | Effect |
| --- | --- |
| Paste | Replaces the sections |
| Back to sections | Replaces the note |
| Clear | Removes whichever they wrote |
| Use our guide | Deletes the row and returns to the shipped sections |
| Remove an added service (GM-32) | Deletes its rows and tasks too |
| Add a task | A row in `own_task`, `own-<n>`, after ours. A blank name, or one a tab already has, ignoring case, adds nothing |
| Rename or remove a task | Only one the user added. Remove deletes its guide too |

- **Updates.** A plugin update brings a newer file and keeps the status and the user's guide.
  - Where the shipped sections no longer match the stored fingerprint, the detail shows "Our guide was updated". Saving theirs again stores the new fingerprint, which clears the note.
  - The fingerprint is a fixed FNV-1a hash of the sections, so it does not change between Rust versions.
- **Sources** sit outside the sections, so a new source or date does not count as an update.
  - Sources saved from a proposal are stored beside the user's sections. A guide saved before sources existed reads with none.

The checklist export contains those sections or that note, marked as theirs, and does not contain the address list (GM-27).

- **The table** has a "Suggested" column, a "Shipped guide" column that says for each task whether ours exists or our sources do not cover it, and a "Your guide" Yes or No column.
- **Markdown** adds a "Your guides" part after the table, one heading per service and one per tab. A task the user added is marked so.
- **CSV** adds every tab's guide as plain text in one more cell.

Find and Check (GM-29) send the assistant a subject that names the row and the tab, joined by a control character no name holds. The request adds the task's name to the service name and domains, and Save stores the proposal on that tab only.

The provider list (GM-03) lives in the same `data/` folder, in one `providers.toml`, with the date of the snapshot it came from.

- **Entries.** Each states the same five facts: privacy, price, own domain, encryption, and storage. A new provider is another entry, and another row on the page.
- **Order.** The list keeps file order. Nothing is scored, sorted, or hidden.
- **Pick** (GM-04). One row in the plugin database, in `provider_pick`. A pick whose provider has left the snapshot reads as no pick.

## Guides tab

GM-35 to GM-41, added 2026-11-13. The tab finds and checks guides for many services in one run through core's Claude web task (D-APP-041), and replaces the catalog tool, which is removed in chunk 37d (D-GM-064). The code is in `backend/src/services/guides/`, and the screens in the Accounts page's `Guides` tab.

What this tab and a service's guide tabs both read is in `backend/src/services/guide_store/`: the found guides, the flags, the dates checks gave our guides, and the Guides part's SQL, `store.rs` and `found_rows.rs`. So `services::guide` never imports `services::guides` (NAME-016). The URL checks, a host under a domain and one page's form, are in `backend/src/services/web_address.rs` (MOD-204).

- **Lists.** Find new, Check existing, and Review are queries over the checklist, the shipped catalog, and `found_guide`, grouped as the checklist (GM-15). Nothing is cached, so a new scan or an added service shows at once.
- **First ticks** go down the importance score across categories, not the checklist's order, and pass over a service whose only kind is mail the user wrote, as a held row (D-GM-188, D-GM-195, D-GM-200).
- **Request.** One web task per service (D-GM-071), built from a fixed struct.
  - It holds the service name, its public domains, the category, and the tasks its category asks (D-GM-057). A check adds the current sections and why they may be stale.
  - It never holds mail, subjects, counts, kinds, dates, or addresses (SEC-MIN).
  - The system prompt is `data/guides-prompt.md`, carried over from the catalog tool's `prompt.md`.
- **Web limits.** Search is open. A fetch may reach only the service's domains and their subdomains (D-GM-072). A service with no domains, such as one added by name, has no fetch and is left out with the reason.
- **Model.** `claude-sonnet-5-5` with adaptive thinking at its default effort (D-GM-067), pinned in core (D-APP-069), and changed only by an app update.
- **Run.** A run is a plugin job, 3 services at a time.
  - It starts the next service only while spend plus that service's estimate stays within the cap (D-GM-068).
  - Stop lets what started finish, and starts nothing more.
  - A run the app's exit cut short is marked stopped at the next start, and keeps what it found.
- **Estimate.** Fixed figures per task and kind until the user's own runs hold 10 services, then the average of those, per kind (D-GM-073). A Find new service starts at $0.06, plus $0.02 a task past one (D-GM-121).
- **Ask and cap.** The Fetch confirmation is the run's Ask each time prompt: one yes covers that run's services (D-GM-119). The cap takes $0.10 to $100, rounded to cents (D-GM-120).
- **Checks.** The catalog tool's `apply` checks move here: the reply matches the schema, every link and source is https and on the service's domains, every source is a page Claude fetched, and the steps are not junk (D-GM-063). A reply that fails is not kept, and its service says why.
- **Found guides.** One row per service and task in `found_guide`: the sections as JSON, the sources, the run, the date found, and the date checked, empty until the user checks it.
  - A check that still matches updates the date and sources of the guide it checked. For ours, that is a `checked_guide` row, shown in place of the shipped date.
  - The detail chooses Mine, then Found while newer than ours, then Ours (D-GM-066).
- **Flags.** `guide_flag` holds a service, a task, and the user's reason. The reason is never sent: the request says only that the user flagged it.
- **Runs.** `guide_run` holds each run's date, cap, spend, and per-service results, for the summary and Review's groups. Spend counts toward core's monthly total too.
- **Add to shipped catalog** (GM-41, D-GM-074). Behind the `dev-catalog` Cargo feature, which only `pnpm dev` turns on, and a release build refuses.
  - It sits on a service tab's checked found guide (D-GM-134). The dialog shows the service's file in the repository copy now and after, and names the found guides that stay here: Delete account and the user's own tasks.
  - The repository copy is a folder picked in the dialog and remembered as a save folder for its `plugins/uplink/data/services` (D-GM-135). The app reads that folder's files and passes them in, so the plugin never sees the path.
  - `services/ship` builds the file with the TOML writer carried over from the catalog tool, proves it loads beside the other files, and writes it. Only the catalog and the checked found guides go in, never anything from the archive.
  - Its commands are in `dev-bindings.ts`, and the UI loads its dialog behind `__DEV_CATALOG__`, so an everyday build has none of it (D-GM-136).
  - **In bulk** (GM-41.14 to 41.18, D-GM-156 to D-GM-159). The Guides tab's Ship view, behind the same flag, lists the services that have a checked found guide.
  - `ship_candidates` runs the existing preview for each one against the repository copy's files, and sorts them into new, changed, and date only. Date only means the guides still match ours, so those are counted and hidden by default.
  - `ship_write_many` takes the ticked services. It builds and load-checks every file first, then writes the ones that pass, one `save_in_folder` each. It returns what was written and each failure with its error.
  - Both paths share `preview()`, so a service's file is the same as the single write would produce.
  - **Own guides from the side panel** (GM-41.19 to 41.22, D-GM-160 to D-GM-163). `preview()` also takes an own guide for one of our tasks that has a source; its checked date is the date it was saved.
  - `own_guide` has no saved date or edit mark today, so 37s adds a migration: `saved_on`, set by a proposal's Save, and `edited`, set by a later editor Save. Rows saved before it have no `saved_on` and are left out until saved again.
  - Two more dev-only commands in `apps/desktop/src-tauri/src/commands/uplink/ship.rs` read the folder once and pass the files in. The UI is `guide/ship/ShipList.tsx`, loaded lazily like `ShipButton`.
- **Stand-in.** `tools/testdata-base` gets a stand-in Claude that answers the Messages API with canned search and fetch blocks and replies built from the synthetic services, including a refusal, a wrong key, no credit, a page off the service's domains, and a planted link (D-GM-075).

Moved from the catalog tool, and then deleted with it: the request and reply shapes, the checks, the TOML writer, and the prompt. Dropped (D-GM-076): the candidate list and `catalog-state.toml`, page hashes, and Haiku's categorising.

## Category suggestions

GM-42, with AI on and Claude connected. The code is in `backend/src/services/suggest/`, and the strip, the button, and the marks in the checklist.

- **Request.** Core's web task with search and page reading off: no searches, no fetches, no domains (D-GM-197). It needs the manifest's own tool line, `suggest-categories`, so its Ask each time, Allow, or Off is the user's.
- **What is sent.** 50 services a request (D-GM-198): each one's name from the scan, its domain label or its list's name (D-GM-193), and its domains. Never mail, subjects, counts, years, kinds, or addresses (SEC-MIN).
- **Which services.** Every row whose category is from its mail or from nothing, with no suggestion yet (D-GM-191, D-GM-209). A service added by name is never sent (D-GM-210).
  - Only the ones the confirmation listed: its yes sends their keys back, the start keeps those still waiting in `suggest_run_service`, and the run, and a resume, send only those (SEC-117). A row the scan finds after the list was read waits for the next run.
  - A start lock in the shell holds the running check and the start together, so two starts cannot both run (ERR-094).
- **Reply.** JSON, by a schema: for each service a category id from the set, and an account answer of yes, no, or unsure.
  - A category not in the set, Unsorted included, leaves that service as it was; capitals and spaces at either end are forgiven; a missing or odd account answer counts as unsure (D-GM-192, D-GM-211, D-GM-212).
  - A reply over 256 KB, or one that names a service twice in two ways, keeps nothing for those services (D-GM-213).
  - A request that fails leaves its 50 as they were, and nothing is retried on its own.
- **Kept.** One `category_suggestion` row a service (D-GM-203). Confirm, one or all, sets the user's category and marks the row confirmed; the account answer stays for the score.
- **Run.** A plugin job, one request at a time; a pause stops between requests.
  - Claude or the assistant off, or the account refused, ends the run, so nothing more is sent.
  - The confirmation is the Fetch confirmation's pattern. Each request is estimated at 3 cents and capped at 6, from a measured run on 2026-11-27 (D-GM-214). The confirmation shows the estimate and the most the run can cost; there is no cap to set (D-GM-219). Spend counts toward core's monthly total.
- **Placing.** An unconfirmed suggestion places the row after the user's move and our list, and before the kind rule, with the assistant's mark (D-GM-215). Its account answer of yes counts as an account kind in the score, confirmed or not (GM-15.9).
- **Prompt.** `data/categories-prompt.md`, with the category list and what each holds.

## Monitor

GM-21 watches the new mailbox, not Gmail, because forwarded Gmail lands there.

- **Over IMAP.** Where the new mailbox has IMAP and the Move copy is signed in, the plugin reads the headers of forwarded mail in its Inbox, read-only (EXAMINE and PEEK).
  - A message counts when a delivery or forwarding header names the old Gmail address.
  - It checks at launch and then every 15 minutes while the app is open, as a job. It is not a background service.
- **From a newer Takeout.** Where the new mailbox has no IMAP (Proton, Tuta), is not signed in, refuses the sign-in, or cannot be reached, the user can bring in a newer Takeout.
  - It is kept under its own file key, `takeout-watch`. Only messages newer than the Prepare archive's newest are read.
  - The Prepare archive, its scan, and the move are not touched.
- **Proposals** use the scan's organization rules and are kept as `service` rows with a proposal state, pending, accepted, or dismissed, and their facts in `service_scan` (D-GM-171). An accepted one shows as a checklist row with its domains, so the catalog still names it and attaches its guide.
- **Retire** records the backup and the choice. Either choice sets the journey to finished.

## What the plugin never does

- It never changes the email on a service for the user. The user opens a link from the guide and marks the status.
- It never deletes the Gmail mailbox. GM-23 guides the user to Google's own delete page.
- It never sends mail without the GM-20 confirmation.

## Optional assistant

The helper's instructions are in `plugins/uplink/data/assistant.md`, and the manifest recommends Gemma 4 E4B. With AI off these tools are not registered.

With AI on, `backend/src/assistant.rs` builds these tools:

- **Providers on screen** (GM-05). It comes with a few suggested prompts. Its answer does not pick, reorder, or hide a provider.
- **Why a sender was flagged** (GM-28). Asking does not move the category.
- **Draft of the notification** (GM-30). A draft is the two addresses and the current message, kept in `tell_message` with a flag until "Back to the template".
- **Guide proposal** (GM-29), in `backend/src/services/guide_proposal.rs`.
  - Find or Check gives core the service name, for the user's tool, and the name and domains, for the model.
  - The reply is JSON read into sections, and each link shows its whole address. A link is marked when its registrable domain, by the `psl` crate, is not one of the seen domains.
  - Nothing is stored until the user saves it as their own guide. Save asks first when they already wrote one, and leaves out a link that is not https.
  - The proposal does not mark the row done. The shipped file is unchanged.

## Follow-ups for Step 1

The Takeout wording was accepted on 2026-10-28. GM-01 is bringing in a Takeout archive. GM-25 is removed and merged into it. GM-02 and GM-21 say the archive is a snapshot. The categorization and guide wording was accepted on 2026-10-29, and this file was brought in line with it the same day. The decisions are in [decisions](../../log/decisions/).
