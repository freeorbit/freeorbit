# De-Google Gmail architecture

Step 3 for the plugin. It follows the [app architecture](../../app/architecture.md) and the [project structure](../../app/project-structure.md). The code lives in `plugins/degoogle-gmail/`. Story IDs are from [user-stories.md](user-stories.md).

A library named here is a candidate. It is still asked about before it is added in Step 4. Provider limits are from the [landscape snapshot](../../research/landscape.md) and are rechecked before they become product copy.

## Reaching Gmail

The first build does not use the Gmail API or Google sign-in. There is no Google security assessment, and the plugin never holds a Google token.

| Route | Who | What it gives | Stories |
| --- | --- | --- | --- |
| Takeout archive | Everyday path | Mail as mbox, with Gmail labels in each message. Contacts as vCard. Calendars as iCal. The plugin holds no Google credential. | GM-01, GM-02, GM-07 to GM-10, GM-13 |
| IMAP with an app password | Power user, an option marked Advanced | A live, read-only view of the mailbox. While connected it is the mail source: it feeds the size of the job, the scan, and the mail copy in place of an archive. No contacts or calendars. | GM-26 |

- The Takeout path is read-only by nature: the plugin reads a file the user downloaded. The read is the `takeout-read` job. Core keeps the path. The plugin sees the file name, the size, and a read-only handle.
- IMAP opens folders read-only. The app password is in the keychain and is never shown again.
- The server is one the user types, filled in with `imap.gmail.com`, and approved like the new mailbox's (the manifest's `gmail-imap` line is `user_entered`). Decided 2026-10-30.
- The read (`gmail-imap-read`, in `gmail_imap.rs`) lists every folder and fetches each message's Message-ID, flags, size, and sender with PEEK. A folder is a label: `INBOX` is Inbox, the special-use or `[Gmail]/` folders are Sent, Spam, Trash, Drafts, Starred, and Important, All Mail is no label, and any other folder is a label of that name. One entry per Message-ID, so a message in three folders is one message with three labels, in the same form as the archive's `X-Gmail-Labels`. It saves the same summary and folder sets as the archive read, and each message's labels for the copy.
- The scan and the copy each visit every distinct message once, in folder order, from their own read-only Gmail session. The copy writes to the new mailbox from a second session.
- Connecting forgets an earlier archive's mail. An archive brought in while Gmail is connected adds only contacts, calendars, and filters (`archive_extras`). Disconnecting forgets the password and keeps what was read, scanned, or copied. An archive brought in after a disconnect becomes the mail source again.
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
- The guided path (chunk 14) saves three things to save targets: one mbox with the ticked folders, one vCard file, and one iCal file per ticked calendar. Each save is a job. The mail save copies whole messages byte for byte in pieces, so a message of any size is kept and only its headers are held, checkpoints every 64 messages, and on resume trims the file to the last checkpoint. The archive read records the messages per set of folders and each calendar's event count, so the lists show before anything is saved. A message stays in the mbox while any of its folders is ticked.
- Folders come from `X-Gmail-Labels`. Important, Starred, Unread, Opened, All Mail, and the Category labels are flags, not folders. A message with no folder label is Archived. Spam and Trash start unticked.
- The check (GM-10) counts the Gmail side from what was saved. For a provider the plugin cannot read, the user types the provider's count. A difference stays open until it is the same or accepted.

## Forwarding and filters

- Forwarding (GM-11) is set in Gmail's own settings. The plugin guides the steps and records the choice. It does not write to Gmail.
- Labels come from the mbox: every folder from `X-Gmail-Labels` that is not one of Gmail's own. Filters come from an XML file under the archive's `Mail` folder with "filter" in its name, read during the Takeout read with quick-xml. Without one, the step tells the user where to read them in Gmail (GM-12). Marks are kept per filter (by its lines) and per label (by name), and a new archive clears them.
- Forwarding stores only what the user says they did: added, confirmed, on, and whether Gmail keeps a copy. "I turned it off" clears it.

## Telling contacts

- The Takeout read keeps each contact's name and email addresses (from the "All Contacts" file when there is one) and the user's own Gmail address (the most common Delivered-To, then To). They stay on this computer.
- The template fills in both addresses. The user's picks and edits are kept until they send.
- Where the provider takes IMAP, the send is a job: one message to each person over SMTP with lettre, from the new address, signed in with the same app password as the copy. The SMTP server is the provider's (`smtp_host`), approved when the user confirms the send. A per-person result is kept, and a retry sends only to those who failed. A dropped connection fails the rest without trying them.
- Elsewhere (Proton, Tuta) the step copies the addresses for Bcc, the subject, and the message to the clipboard, and "I sent it" records those people as told. Only the address and the name are kept, never the message.

## Scan and checklist

- The scan (GM-13) reads headers only: who wrote, who the user wrote to, subject, date, list headers, and Gmail's category labels. It groups by the organization's domain. A bulk platform is not the row when the headers name the organization. It reads them from the mbox, or over IMAP in advanced mode. Message bodies are not read or stored. The scan list shows the count, the years, the kinds, and the category. It does not show domains, addresses, subjects, or bodies. A service the user adds by name (GM-32) starts Unsorted, with no domains or addresses, and says there is no mail behind it.
- A catalog hit on a domain or a service address names the service, attaches its guide, and sets its category (GM-14). On a miss, one clear kind may suggest a category. Statement or invoice suggests Finance. Receipt, order, or shipping suggests Shopping. Subscription suggests Subscriptions. List headers suggest Newsletters. Sign-up, welcome, verify, password or security, mail the user sent, and repetition assign nothing. Kinds that conflict, or none of those kinds, leave the service Unsorted. Social, Work, Government, and Health come from the catalog or from the user. Domains live only in the catalog. A category the user sets wins, including over a later plugin update.
- The suggested order (GM-15) ranks Finance, Government, and Health ahead of Newsletters and Shopping, and is labeled as a suggestion. The user can reorder.
- The checklist, statuses, the user's category moves, the user's own guide, and dismissed proposals are rows in the plugin's SQLite file. They survive pause, restart, update, and backup (GM-17, GM-18, GM-31). The shipped catalog is not in that file.
- The open service shows the message count, the earliest and latest date, the kinds, and the domains and service addresses seen in this archive, on one line. Past the first domain they sit behind "+N". It does not list every address in the catalog, and it does not show subjects or bodies.
- The estimate in GM-02 comes from a quick pass over the headers before the full scan.

## Service catalog and guide

The guide is an app piece (APP-24). The app draws it. The plugin supplies the sections. It is separate from the step help strip (APP-23).

The catalog ships with the plugin, in `plugins/degoogle-gmail/data/services/`, one TOML file per service. A file names the service, the domains and service addresses it matches, one category, and ordered sections. A section has a heading and either `text`, a paragraph, or `steps`, a list of strings shown numbered. It may have link buttons. Each button is a label and an address. A section may have none. A button address is `http` or `https`. A file with a guide also lists its sources, each a label and a web address, and the date they were checked. An unknown service shows the honest gap the story already specifies (GM-16).

The service detail command returns the facts line (count, years, kinds, and the domains and addresses seen in this archive), the shipped sections, the user's own guide if any, and whether our guide was updated since they saved theirs. The UI draws the sections with the ui-kit `Guide`. A link button opens its address in the system browser through `tauri-plugin-opener`. The app's capability allows `http` and `https` only, and the plugin UI checks the scheme too.

The user's own guide (GM-31) is stored in the plugin's SQLite file, not in those TOML files. It is one row per checklist row in `own_guide`: the row key, either the sections as JSON (the same shape, including their buttons) or one pasted note, and a fingerprint of the shipped sections at the time they saved. Paste replaces the sections. Going back to sections replaces the note. Clear removes whichever they wrote. "Use our guide" deletes the row and returns to the shipped sections. Removing an added service (GM-32) deletes its row too. A plugin update brings a newer file and keeps the status and the user's guide. Where the shipped sections no longer match the stored fingerprint, the detail shows "Our guide was updated". Saving theirs again stores the new fingerprint, which clears the note. The fingerprint is a fixed FNV-1a hash of the sections, so it does not change between Rust versions. Sources sit outside the sections, so a new source or date does not count as an update. Sources saved from a proposal are stored beside the user's sections, and a guide saved before sources existed reads with none.

The checklist export contains those sections or that note, marked as theirs, and does not contain the address list (GM-27). The table has a "Your guide" Yes or No column. Markdown adds a "Your guides" part after the table, one heading per service. CSV adds the guide as plain text in one more cell.

`tools/catalog` is planned and not built yet. It will draft and refresh service files, sending only the missing and outdated ones. It is not part of the app, and the plugin does not depend on it. A Takeout is used locally to learn domains and service addresses. The model is asked for the same fields as JSON, from the service name, those domains, and public help pages it finds by web search. It does not see subjects, bodies, or a person's addresses. The tool checks the JSON and writes that service's TOML. A person reviews the file before it ships. The plan is in [catalog-tool.md](catalog-tool.md).

The provider list (GM-03) lives in the same `data/` folder, in one `providers.toml`, with the date of the snapshot it came from. Each entry states the same five facts: privacy, price, own domain, encryption, and storage. A new provider is another entry, and the page shows it as another row. The list keeps file order. Nothing is scored, sorted, or hidden. The picked provider (GM-04) is one row in the plugin database, in `provider_pick`. A pick whose provider has left the snapshot reads as no pick.

## Monitor

GM-21 watches the new mailbox, not Gmail, because forwarded Gmail lands there. Where the new mailbox has IMAP and the Move copy is signed in, the plugin reads the headers of forwarded mail in its Inbox, read-only (EXAMINE and PEEK). A message counts when a delivery or forwarding header names the old Gmail address. It checks at launch and then every 15 minutes while the app is open, as a job. It is not a background service. Where the new mailbox has no IMAP (Proton, Tuta), is not signed in, refuses the sign-in, or cannot be reached, the user can bring in a newer Takeout. It is kept under its own file key, `takeout-watch`, and only messages newer than the Prepare archive's newest are read. The Prepare archive, its scan, and the move are not touched. Proposals use the scan's organization rules and are kept in `watch_proposal` as pending, accepted, or dismissed. An accepted one shows as a checklist row with its domains, so the catalog still names it and attaches its guide. Retire records the backup and the choice, and either choice sets the journey to finished.

## What the plugin never does

- It never changes the email on a service for the user. The user opens a link from the guide and marks the status.
- It never deletes the Gmail mailbox. GM-23 guides the user to Google's own delete page.
- It never sends mail without the GM-20 confirmation.

## Optional assistant

The helper's instructions are in `plugins/degoogle-gmail/data/assistant.md`, and the manifest recommends Gemma 4 E4B. With AI on, `backend/src/assistant.rs` builds tools for a question about the providers on screen (GM-05), why a sender was flagged (GM-28), and a draft of the notification (GM-30). The provider tool comes with a few suggested prompts, and its answer does not pick, reorder, or hide a provider. Asking why a sender was flagged does not move the category. A draft is the two addresses and the current message, kept in `tell_message` with a flag until "Back to the template". A guide proposal (GM-29) is in `backend/src/services/guide_proposal.rs`. Find or Check gives core the service name, for the user's tool, and the name and domains, for the model. The reply is JSON read into sections, and each link shows its whole address. A link is marked when its registrable domain, by the `psl` crate, is not one of the seen domains. Nothing is stored until the user saves it as their own guide, and Save asks first when they already wrote one, and leaves out a link that is not https. The proposal does not mark the row done. The shipped file is unchanged. With AI off these tools are not registered.

## Follow-ups for Step 1

The Takeout wording was accepted on 2026-10-28. GM-01 is bringing in a Takeout archive. GM-25 is removed and merged into it. GM-02 and GM-21 say the archive is a snapshot. The categorization and guide wording was accepted on 2026-10-29, and this file was brought in line with it the same day. The decisions are in [decisions.md](../../workflow/decisions.md).
