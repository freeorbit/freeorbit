# De-Google Gmail open questions

Unresolved. The default in each case is what the stories already assume. A change goes in [decisions.md](../../decisions.md) before the stories are rewritten.

## Overview grouping (Step 2)

[design/direction.md](../../design/direction.md) assumes the overview groups the ten phases into four blocks: Prepare, Move, Accounts, and Finish. Whether that grouping holds, and whether Accounts deserves more than one block, is open until the overview is drawn and reviewed.

## How the plugin reaches Gmail

Answered 2026-10-27 in [architecture.md](architecture.md). The everyday path is a Takeout archive. Advanced mode adds IMAP with an app password. The first build does not use the Gmail API.

## Choose a provider, revised 2026-10-28

Stories and flows now list each provider's offerings and let the user pick. There is no questionnaire. The list is the current snapshot, so a later provider is another row with the same facts. GM-05 is suggested prompts in the assistant panel, and the answer does not change the list or the pick.

The frames `gm-prepare` and `gm-prepare-ai`, the provider paragraph in [architecture.md](architecture.md), and the Prepare page from chunk 7 were updated the same day. Still open:

- The stories, flows, and frames await review.
- [test-data.md](test-data.md) was refreshed for the revised stories the same day. Its proposed rules were accepted, except a `.test` new address on a synthetic provider. Its new gaps await review.
- The privacy and encryption lines in `providers.toml` are draft copy. The free tiers and custom domains were rechecked, but those two lines were not.

## Stories to reword for the Takeout path

Answered 2026-10-28. Ken accepted the wording. GM-01 is bringing in a Takeout archive. GM-25 is removed and merged into GM-01. A bare mbox is not a separate door. GM-02 and GM-21 say the archive is a snapshot: mail that arrives after the export is not in it, and the monitor watches the new mailbox. The feature in GM-21 is still chunk 17. The decision is in [decisions.md](../../decisions.md).

## How the plugin writes to the new provider

Answered 2026-10-27 in [architecture.md](architecture.md). The plugin copies over IMAP where the provider allows it, and guides the user to the provider's importer for Proton, Tuta, and plans without IMAP. Contacts and calendars are vCard and iCal files the user imports.

The free-tier lines in the comparison were rechecked on 2026-10-28 and live in `plugins/degoogle-gmail/data/providers.toml`. Still open: each provider's current IMAP and SMTP limits per plan, for the move in chunk 14. Those are rechecked against the provider's own pages before that chunk.

## Where the per-service instructions come from

Answered 2026-10-27. A small catalog we maintain ships with the plugin, in `plugins/degoogle-gmail/data/`. See [architecture.md](architecture.md). A newer catalog, and the Accounts step help, arrive with the plugin update (APP-05). There is no separate guide download. Decided 2026-10-28, in [decisions.md](../../decisions.md).

- A community catalog, with some review before a link is shown, is still a later idea. It depends on the project being open source and on a trust decision that is not made.
- What we show when a service is unknown is already specified: an honest gap, and the row can still be marked.
- Sending a found link for review is still open. An explicit send of only the service name and the guide the user wrote waits until there is somewhere to review it. Until then, GM-31 keeps the user's own sections or pasted note on this machine and does not send them.

## Catalog tool and guide shape (reopened 2026-10-29)

The match order, the guide sections, the pasted note, the assistant proposal, the catalog files, and where the maintainer tool lives are in the stories and in [decisions.md](../../decisions.md). Still open for Step 3:

- [architecture.md](architecture.md) was brought in line on 2026-10-29. Ken accepted the test-data refresh's proposed rules the same day. Chunk 9 is already built and is not rebuilt for this wording. Chunk 10 was built the same day. Chunk 11 is the next build.

## Checklist status frames (chunk 11)

Checked 2026-10-29 against `gm-accounts`, `gm-accounts-no-guide`, `gm-accounts-reorder`, and `gm-accounts-scan`.

- **GM-32. Add a service by name.** Answered 2026-10-29, see [decisions.md](../../decisions.md). Drawn on `gm-accounts-added` and `gm-confirm-remove-service`. Waiting for Ken to accept the frames.
- **GM-27. Export the checklist.** Answered 2026-10-29: Export at the end of the tab row while advanced mode is on, Markdown or CSV. Drawn on `gm-accounts-added`. Waiting for Ken to accept the frame.
- **Bordered groups.** Answered 2026-10-29: each category group is a bordered box with lines between rows, the name above it, and a chevron that collapses it. Redrawn on `gm-accounts` and `gm-accounts-added`. The other Accounts frames follow once Ken accepts.

Next is not an open question. `gm-accounts` shows "Next: Wise", and `gm-accounts-no-guide` shows "Next: Chase", which is the first row again. Ken accepted those frames. Next opens the next service in the current list and wraps.

GM-17 and GM-18 are on `gm-accounts`: the counts, the two filters, the status on each row, and "What did you do?". Those are in progress. The button "Changed the email" records done, "Unsubscribed" records unsubscribe, "Delete account instead" records delete account, and "Skip" records skipped, matching the count labels on that frame.

## Service guide frames (chunk 12)

Checked 2026-10-29 against `gm-accounts`, `gm-accounts-no-guide`, `gm-accounts-own-guide`, and `gm-accounts-added`. Ken answered each one the same day, see [decisions.md](../../decisions.md).

- **GM-31. Editing a guide has no frame.** Edit guide, Write a guide, Edit, and Use sections lead to an editor no frame shows. Answered: draw `gm-accounts-edit-guide` first. Waiting for Ken to accept that frame. The editor is not built until then.
- **APP-24. Numbered steps and the collapsed count.** Answered: a section's text is a paragraph or numbered steps, and a collapsed section shows how many steps and links it holds. "2 tips" becomes "2 steps".
- **GM-16 and GM-31. What View does.** Answered: View shows our guide in place, read-only, with Back to yours. The note stays until Use our guide or an edit.
- **GM-16. Kinds in the open service.** Answered: "Why it is on your list" names the kinds too.
- **Opening a link.** Answered: the official Tauri opener plugin, for http and https only.
- **Shipped guide text.** Answered: real guide text comes later through `tools/catalog`. Chunk 12 is tested on the synthetic guides.

## New mailbox setup frames (chunk 13)

Checked 2026-10-29 against `gm-prepare` and `gm-move`. GM-06 and GM-24 had no open step. Ken chose to draw the frames before building, and to save the guide and the address only. See [decisions.md](../../decisions.md).

`gm-prepare-setup`, `gm-prepare-setup-refused`, and `gm-prepare-own-domain` were redrawn and Ken accepted them on 2026-10-29.

An own-domain address with advanced mode off is accepted (decided 2026-10-29). Still open:

- **International domains.** A domain with accented or non-Latin letters is refused for now. Accepting it needs the `idna` crate, a new dependency.
- **Synthetic provider snapshots.** D12 Base is built in `tools/testdata`, with a `DLPH-SETUP-GUIDE-<n>` marker in each provider's signup note, and is used through the plugin's `*_with` calls, as the service catalog is. The app itself always shows the shipped list. Grows, Many, and Single wait for a GM-03 chunk. `setup-guide-missing` asserts only that the parser refuses it, until a story decides what the step shows.
- **Signup notes.** The per-provider line under "create the account" in `data/providers.toml` was written from memory on 2026-10-29. Check each against the provider's signup page.
- **Mailfence signup page.** The Mailfence site blocked the check on 2026-10-29, so its setup button opens the home page. Confirm the signup address and set `signup` in `data/providers.toml`.

## Does the plugin ever change the email for the user?

The default is no. The user opens the service and follows the instructions. The plugin records the status.

Automating the change would mean storing credentials or driving a browser on banks and shops. That is a different product, with a different risk. Leave it out unless a later decision says otherwise. If it is ever in scope, it stays opt-in per service and never becomes the path GM-16 requires.

## Test data

The process is agreed, in [test-data.md](../../process/test-data.md). The spec is [test-data.md](test-data.md), and its Gaps section lists what the stories leave unclear for testing. Most of those gaps follow from the Takeout rewording above. Still open:

- **Shape check of a real Takeout export (chunk 8).** A script Ken runs on his own export. It prints the folder layout, file names, counts, every header name it sees, the encodings it sees, and the line endings (LF, CRLF, or mixed). It never prints a header value. Ken reads its output before sharing it. Decided 2026-10-28.
- **A fake new mailbox (chunk 14b).** Answered 2026-10-30: GreenMail in a Podman container, built. GreenMail cannot fill a quota or turn away one message, so the full-mailbox and turned-away paths are tested only through their messages, not end to end. The test-data spec's D08 still names CardDAV and CalDAV fakes, which the first build does not use.
- **Keychain during test runs (chunk 14b).** Answered 2026-10-30: any data folder other than the real one uses a separate keychain service name.

## Smaller questions for Step 3

- How "estimate of linked services" in GM-02 is counted: a quick pass over the headers before the full scan, counting the same organizations GM-13 would. How wrong it is allowed to be is still open, until Step 4 measures it on real archives.
- Monitoring: answered. It watches the new mailbox, checking at launch and while the app is open. It is not a scheduled background service. How long the phase lasts is the user's choice, because they decide when to retire.
- "Delete the mailbox" in GM-23: answered. The plugin guides the user to Google's own delete page and calls no delete API.

## Move frames (chunk 14)

Checked 2026-10-29 against `gm-move`. It showed an IMAP copy to Proton, and the folder choice, the guided import, contacts, calendar, and the check had no frame. Ken split the chunk and chose to draw first. `gm-move-guided`, `gm-move-contacts`, `gm-move-calendar`, `gm-move-check`, and `gm-overview-guided` are drawn, and `gm-move` and the running and waiting overviews show Fastmail for 14b. Ken accepted them on 2026-10-30.

- **Proton and Tuta import steps.** The frames name Proton's import page, contacts, and calendar in general terms. The exact pages and whether each takes an mbox, a vCard, and an iCal file are checked against Proton's and Tuta's help pages before the step text and links ship.
- **Folder list for the test data.** The spec's D05 asks which system labels are folders. Decided 2026-10-30 ([decisions](../../decisions.md)). The generator's mail has only Inbox and four user labels, so Spam, Trash, and the flags are not exercised yet. The next refresh that touches GM-07 can bring D05 in line.
- **Tuta and Proton import links.** The step buttons open each provider's app (`mail_import`, `contacts_import`, `calendar_import` in `data/providers.toml`), not a checked import page.
- **IMAP servers and app-password pages.** `imap_host` and `app_password_page` in `data/providers.toml` were written from memory on 2026-10-30. Check each against the provider's help, and which plans allow IMAP.

## Testing with real providers (deferred)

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
- **Gmail's wording.** The forwarding steps name Gmail's settings and options (Forwarding and POP/IMAP, "keep Gmail's copy in the Inbox", "delete Gmail's copy", "Disable forwarding") from memory. Check them in Gmail.

Each check that passes, or turns up a fix, is logged here with the date. The rows above replace the scattered "written from memory" lines once they are checked.

