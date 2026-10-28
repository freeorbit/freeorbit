# De-Google Gmail architecture

Step 3 for the plugin. It follows the [app architecture](../../app/architecture.md) and the [project structure](../../app/project-structure.md). The code lives in `plugins/degoogle-gmail/`. Story IDs are from [user-stories.md](user-stories.md).

A library named here is a candidate. It is still asked about before it is added in Step 4. Provider limits are from the [landscape snapshot](../../research/landscape.md) and are rechecked before they become product copy.

## Reaching Gmail

The first build does not use the Gmail API or Google sign-in. There is no Google security assessment, and the plugin never holds a Google token.

| Route | Who | What it gives | Stories |
| --- | --- | --- | --- |
| Takeout archive | Everyday path | Mail as mbox, with Gmail labels in each message. Contacts as vCard. Calendars as iCal. The plugin holds no Google credential. | GM-01, GM-02, GM-07 to GM-10, GM-13 |
| IMAP with an app password | Power user, advanced mode | A live, read-only view of the mailbox. Useful when the account allows app passwords and the user wants live counts. | GM-26 |

- The Takeout path is read-only by nature: the plugin reads a file the user downloaded. The read is the `takeout-read` job. Core keeps the path. The plugin sees the file name, the size, and a read-only handle.
- IMAP opens folders read-only. The app password is in the keychain and is never shown again.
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

## Forwarding and filters

- Forwarding (GM-11) is set in Gmail's own settings. The plugin guides the steps and records the choice. It does not write to Gmail.
- Labels come from the mbox. Filters come from the Takeout mail settings when the archive has them. Otherwise the step tells the user where to read them in Gmail (GM-12). Whether the archive includes filters is checked in Step 4.

## Scan and checklist

- The scan (GM-13) reads headers only: who wrote, who the user wrote to, subject, date, list headers, and Gmail's category labels. It groups by the organization's domain. A bulk platform is not the row when the headers name the organization. It reads them from the mbox, or over IMAP in advanced mode. Message bodies are not read or stored. A service the user adds by name (GM-32) has no mail behind it.
- Senders are grouped into services and put in a category by rules that ship with the plugin (GM-14). The suggested order (GM-15) is a fixed ranking by category.
- The checklist, statuses, the user's category moves, and dismissed proposals are rows in the plugin's SQLite file. They survive pause, restart, update, and backup (GM-17, GM-18).
- The estimate in GM-02 comes from a quick pass over the headers before the full scan.

## Per-service instructions

GM-16 uses a small catalog we maintain. It lives in `plugins/degoogle-gmail/data/` and ships with the plugin. Each entry has the service name, how to recognize its mail, a link to its email-change page, and short steps. An unknown service shows the honest gap the story already specifies.

The provider list (GM-03) lives in the same folder, in `providers.toml`, with the date of the snapshot it came from. Each entry states the same five facts: privacy, price, own domain, encryption, and storage. A new provider is another entry, and the page shows it as another row. The list keeps file order. Nothing is scored, sorted, or hidden. The picked provider (GM-04) is one row in the plugin database, in `provider_pick`. A pick whose provider has left the snapshot reads as no pick.

## Monitor

GM-21 watches the new mailbox, not Gmail, because forwarded Gmail lands there. Where the new mailbox has IMAP, the plugin reads the headers of forwarded mail. It checks once at launch and then while the app is open. It is not a background service. Where the new mailbox has no IMAP (Proton, Tuta), the user can import a fresh Takeout archive to look for new senders.

## What the plugin never does

- It never changes the email on a service for the user. The user opens the link and marks the status.
- It never deletes the Gmail mailbox. GM-23 guides the user to Google's own delete page.
- It never sends mail without the GM-20 confirmation.

## Optional assistant

With AI on, the plugin registers three tools: answer a question about the providers on screen (GM-05), explain a flagged sender (GM-28), and explain a service's steps (GM-29). It also offers to draft the notification (GM-30). The provider tool comes with a few suggested prompts, and its answer does not pick, reorder, or hide a provider. Each tool sees only what is on screen and the plugin's own data. With AI off they are not registered.

## Follow-ups for Step 1

The Takeout wording was accepted on 2026-10-28. GM-01 is bringing in a Takeout archive. GM-25 is removed and merged into it. GM-02 and GM-21 say the archive is a snapshot. The decision is in [decisions.md](../../decisions.md).
