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

The match order, the guide sections, the pasted note, and the assistant proposal are in the stories and in [decisions.md](../../decisions.md). Still open for Step 3:

- Where the maintainer catalog tool lives in the repo. It is not part of the app. A Takeout is used locally to learn domains and service addresses. The model sees the service name, those domains, and public help-page text. It does not see subjects, bodies, or a person's addresses. A person reviews the result before it ships with the plugin.
- The catalog file shape. A catalog entry names the service, the domains and service addresses it matches, one category, and ordered guide sections. The file format is not chosen.
- [architecture.md](architecture.md) and [test-data.md](test-data.md) still describe a link and short steps. Ken accepted the redrawn Accounts frames on 2026-10-29. Step 3 still has to catch up. Chunk 9 is already built and is not rebuilt for this wording.

## Does the plugin ever change the email for the user?

The default is no. The user opens the service and follows the instructions. The plugin records the status.

Automating the change would mean storing credentials or driving a browser on banks and shops. That is a different product, with a different risk. Leave it out unless a later decision says otherwise. If it is ever in scope, it stays opt-in per service and never becomes the path GM-16 requires.

## Test data

The process is agreed, in [test-data.md](../../process/test-data.md). The spec is [test-data.md](test-data.md), and its Gaps section lists what the stories leave unclear for testing. Most of those gaps follow from the Takeout rewording above. Still open:

- **Shape check of a real Takeout export (chunk 8).** A script Ken runs on his own export. It prints the folder layout, file names, counts, every header name it sees, the encodings it sees, and the line endings (LF, CRLF, or mixed). It never prints a header value. Ken reads its output before sharing it. Decided 2026-10-28.
- **A fake new mailbox (chunk 13).** Moving mail, the check step, notify, and monitor need an IMAP and SMTP server to talk to. Candidates: a mail server in a container, such as GreenMail or Dovecot, or a small in-process fake in the tests. It is a new tool, so it is asked about at the start of chunk 13.
- **Keychain during test runs (chunk 13).** Tests use an in-memory store. Open: whether the app started by the app-testing skill writes to a separate keychain service name, or to an in-memory store, so a test password never sits next to a real one.

## Smaller questions for Step 3

- How "estimate of linked services" in GM-02 is counted: a quick pass over the headers before the full scan, counting the same organizations GM-13 would. How wrong it is allowed to be is still open, until Step 4 measures it on real archives.
- Monitoring: answered. It watches the new mailbox, checking at launch and while the app is open. It is not a scheduled background service. How long the phase lasts is the user's choice, because they decide when to retire.
- "Delete the mailbox" in GM-23: answered. The plugin guides the user to Google's own delete page and calls no delete API.
