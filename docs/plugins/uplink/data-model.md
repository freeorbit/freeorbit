# Uplink: data model

What Uplink keeps in its `plugin.sqlite`, how it is shaped, and what removes it (D-GM-169). Chunk 38v rebuilds the schema from this, as one starting migration (D-APP-084), with each part's SQL in its own store module (FREE-STORE), and the code review checks it against this and the [data standards](../../workflow/data-standards.md). Core's file has its own model, in [the app's data model](../../app/data-model.md).

## At a glance

- **Store.** SQLite, `plugins/uplink/plugin.sqlite` in the data folder, through rusqlite with bundled SQLite, following the data standards and their SQLite part. Every table is `STRICT`. Core opens it with WAL, foreign keys, and `secure_delete` on.
- **Size.** 58 tables in 8 parts. The largest is `gmail_imap_message`, up to 250,000 rows; then `takeout_domain`, `service`, and its scan facts, a few thousand each.
- **Main things kept.** What the archive or Gmail held, each service on the checklist with what the user set on it, the guides found for it, how the move to the new mailbox stands, and who was told.
- **The root.** `service` holds every checklist row: scanned, added by name, or proposed by the mailbox watch (D-GM-170, D-GM-171). Every per-service table has a foreign key to it, on delete cascade.
- **Who else reads it.** Core reads `journey` through the plugin API (APP-09). Uplink keeps core's `approved_file.id` in `takeout_file` (FREE-FILE). Nothing else reads this file.
- **Deleting.** Removing an added service is one delete of its `service` row. A rescan rewrites only the scan facts. Delete data (APP-08) deletes the whole file.
- **Exceptions.** Listed under Exceptions below: labels as JSON for size, core's file id with no foreign key, and progress rows with no `updated_at`.

## Parts

Each part's tables are in its own file, in the order a user meets them.

| Part | What it keeps | Tables | Stories |
| --- | --- | --- | --- |
| [Journey and provider](data-model/journey-and-provider.md) | Whether the journey runs, the provider picked, and the new address | journey, provider_pick, new_address | APP-09, GM-04, GM-06 |
| [Archive read](data-model/archive-read.md) | The Takeout files chosen, and what reading them found | takeout_file, takeout_mail_export, takeout_refused, takeout_progress, takeout_domain, takeout_summary, takeout_folder_set, takeout_calendar, takeout_filter_file, takeout_filter, takeout_owner, contact, contact_email, extra_archive | GM-01, GM-02, GM-07, GM-09, GM-12, GM-19 |
| [Gmail over IMAP](data-model/gmail-imap.md) | The Gmail login, its folders, its messages' labels, and a read under way | gmail_imap_account, gmail_imap_folder, gmail_imap_message, gmail_imap_read, gmail_imap_progress | GM-26 |
| [Checklist](data-model/checklist.md) | Each service, what the scan or the watch saw of it, and what the user set | scan_progress, service, service_scan, service_domain, service_address, service_kind, category_suggestion, suggest_run_service, category_rank, own_task, own_guide | GM-13 to GM-18, GM-21, GM-31, GM-32, GM-42 |
| [Guides](data-model/guides.md) | Guide runs, the guides they found and checked, flags, and ticks | guide_run, guide_run_service, found_guide, checked_guide, guide_flag, guide_tick, guide_check_tick, guide_delete_ask, guide_task_pick | GM-35 to GM-41 |
| [Move](data-model/move.md) | The saves, the IMAP copy, the counts checked, and the review | move_choice, move_item, move_mail_progress, move_check, imap_account, imap_folder, imap_progress, review_mark, forward_state | GM-07 to GM-12 |
| [Tell](data-model/tell.md) | Who to tell, the message, and each result | tell_pick, tell_message, tell_result, tell_done | GM-19, GM-20, GM-30 |
| [Finish](data-model/finish.md) | The mailbox watch, the final backup, and Gmail's retirement | watch_state, finish_backup, finish_retire | GM-21 to GM-23 |

What is not in the file:

- **Credentials.** The Gmail and new mailbox passwords are in the OS keychain (see Sensitive data).
- **Mail bodies.** Mail is read from the archive or Gmail each time it is needed.
- **The catalogs.** The service catalog and the provider list ship in `plugins/uplink/data/`; a row names their entries by slug.
- **Saved files.** Mail, contacts, and calendar files go to save targets the user picked, in core's file.

## Conventions

- **Keys.** A table whose rows the code names has `id integer primary key`; `AUTOINCREMENT` where the id is held outside its table: `service`, `own_task`, and `guide_run`, whose ids running jobs and open tabs hold. A list's order is its id order, never `max(n) + 1` (DATA-KEY, MOD-258).
- **The page's key.** The page and the commands still name a service by its `organization`, which is unique. The store modules look up `service.id` from it; no id leaves the backend.
- **A task.** An own or found guide names its task by `task`, a built-in task's id (`change-email`, `other-emails`, `unsubscribe`, `delete-account`), or by `own_task_id`, a task the user added, exactly one of the two. A flag and a checked guide name a built-in task only. An own task's tab id is `own-<own_task.id>`.
- **Time.** An instant is ISO 8601 UTC text to the second, ending `_at`; a day is the user's local day, `YYYY-MM-DD`, ending `_on` (SQLITE-TIME). A flag is `is_` or `has_`, 0 or 1, with a default (SQLITE-BOOL).
- **Sets.** Every state or kind column has a check on its values (DATA-SET), and the code reads it through one enum.
- **Changed rows.** `service`, `own_task`, `own_guide`, `provider_pick`, `new_address`, and `tell_message` have `updated_at`, set by a trigger on each change (DATA-TIME).

## Exceptions

| Rule | Where | Why |
| --- | --- | --- |
| DATA-JSON, D-APP-085 | `gmail_imap_message.labels`, a JSON array the copy matches on | 250,000 messages with a few labels each would be a million child rows, written in one pass; the copy reads every message anyway (D-GM-171) |
| DATA-FK, FREE-FILE | `takeout_file.approved_file_id`, core's `approved_file.id` | Core's file. A row core no longer lists is dropped at the next add |
| DATA-TIME | Progress and checkpoint rows: `takeout_progress`, `scan_progress`, `gmail_imap_progress`, `move_mail_progress`, `imap_progress`, `imap_folder`, `watch_state`, and `guide_run_service` | A pass rewrites them many times a second, and nothing reads when |
| DATA-TIME | Rows a read or a scan replaces whole: the Archive read and Gmail tables, `service_scan` and its children | They are deleted and written again, never changed |
| DATA-TIME | Rows a step sets whole: `move_item`, `move_check`, `move_choice`, `review_mark`, `forward_state`, `tell_result`, `category_rank`, `category_suggestion`, `suggest_run_service`, the Guides tables, and the Finish rows | Each holds the day the stories show where they need one, such as `flagged_on` or `set_on`; nothing reads when else |

## Indexes

Each query a hot path in [hot-paths.md](../../app/hot-paths.md) runs, and the index it uses. Every foreign key that a cascade or a lookup follows has an index, `index_<table>_on_<column>`, unless a key already leads with it.

| Query | Index | Hot path |
| --- | --- | --- |
| Resume a paused read: `takeout_progress` and every `takeout_domain` | Whole reads | Takeout read |
| A pause saves the progress, domains, and folder sets in one commit (ERR-074) | Whole tables replaced, one cached insert each | Takeout read |
| Save the scan: for each organization changed since the last save, one cached lookup of its `service`, then its `service_scan` row, domains, addresses, and kinds replaced (PERF-031, PERF-086) | unique_service_organization; the children's keys lead with service_id | Scan and grouping |
| The scan and the copy read every `gmail_imap_message` | Whole read, by design | Scan and grouping; Copy and save |
| The checklist joins each merged row and suggestion | index_service_on_merged_into_id; category_suggestion's key | Checklist and its commands |
| Save a Gmail read: one cached insert per message (PERF-041) | Primary key on message_id | IMAP read |
| A Gmail read's page lands with its place, one cached upsert per message (PERF-055) | gmail_imap_read's primary key | IMAP read |
| A copy checkpoint updates one `imap_folder` and `imap_progress` | Primary keys | Copy and save |
| Open Accounts: every shown `service` with its scan facts and kinds | unique_service_organization; service_scan's key | Checklist and its commands |
| A status, a category move, or a reorder writes one `service` row | unique_service_organization | Checklist and its commands |
| The Guides tab lists every `found_guide`, joined to `own_task` | unique_found_guide_service_id_task; own_task's key | Guides tab lists and runs |
| A run's services, in position order | guide_run_service's key (guide_run_id, service_id) | Guides tab lists and runs |
| The cost average sums every `guide_run_service` that is `done`, in the database, once per list read (D-GM-073, PERF-087) | None: a whole scan of the table | Guides tab lists and runs |
| Contacts that hold an address (Tell's own-card test) | index_contact_email_on_email | Tell |

## Sensitive data

Each field that is personal or secret, from the [threat model](../../app/threat-model.md). The whole file sits in the data folder, readable only by the user.

- **Plain in the file.** Nothing here is encrypted at rest. A backup encrypts the file with the user's passphrase.
- **Deleted for real.** `secure_delete` overwrites a deleted row. Core sets it for every plugin's file.
- **Never in a log.** Personal data is not logged (SEC-STORE).

| Field | Why it is sensitive | How it is kept |
| --- | --- | --- |
| Gmail password | A secret: the Gmail app password | Keychain only, key `gmail-imap-password`, tied to host `gmail-imap` |
| New mailbox password | A secret: signs in to copy, send, and watch | Keychain only, key `new-mailbox-password`, tied to host `new-mailbox-imap` |
| `takeout_owner.address`, `gmail_imap_account.username` | The owner's Gmail address | Plain. Fills the template and finds forwarded mail |
| `new_address.address`, `imap_account.username` | The owner's new address and login | Plain |
| `contact.name`, `contact_email.email` | Other people's names and addresses | Plain. Not in the checklist export or the hand-over |
| `tell_pick.email`, `tell_result.email`, `tell_result.name` | Other people's addresses and names | Plain. Sent only as the user's own message |
| `tell_message.subject`, `tell_message.body` | The user's own words, with both addresses | Plain. Sent only on the GM-20 confirmation |
| `service`, `service_scan`, `service_domain`, and `suggest_run_service`'s `shown_name` and `shown_domains` (a JSON list) | The services someone uses: their bank, their care | Plain. The hand-over sends only names and domains (GM-33). The run's copy is emptied when the run finishes or the next starts |
| `service_address.address` | Service addresses that wrote to the user | Plain. Never in the export (GM-27) |
| `service_scan.unsubscribe_url` | A link that can carry the user's own token | Plain. Never exported or handed over (GM-16) |
| `takeout_domain`, `takeout_folder_set.folder_names`, `gmail_imap_message` | Who wrote, label names, and Message-IDs | Plain, until the archive is forgotten |
| `takeout_filter.criteria`, `takeout_filter.action`, `review_mark.name` | Filters can name people and forwarding addresses | Plain, until a new archive |
| `own_guide.guide` | The user's own notes | Plain. In the export, marked as theirs |
| `guide_flag.reason` | The user's own words about a guide | Plain, up to 500 characters. Never sent (D-GM-128) |

- **No keychain reference is stored here.** The two keys are constants in the code. Core keeps the list of keys a plugin set, in `app.sqlite`, so it can delete them.
- **Mail never reaches Claude.** A guide run sends only a service's name, domains, category, and tasks (SEC-MIN).

## Keeping and deleting

Nothing here expires on a timer. A row stays until a user action replaces or clears it, or the plugin's data is deleted.

- **How long.**
  - What the user set on a service stays across a rescan, a restart, an update, and a backup (GM-17, GM-18, GM-31): it is on the `service` row, or in a table that cascades from it.
  - What was read stays until a new source replaces it: the Archive read and Gmail tables, and the scan's `service_scan` rows.
  - `guide_run` and `guide_run_service` are kept for every run, for the summary, Review, and the cost average.
  - A watch proposal stays in every state, so a dismissed sender stays dismissed.
- **Deleting.**
  - Plugin data comes off only as the whole file, through core's uninstall and delete-data paths.
  - Each action below lists what it takes with it.

| Action | What it deletes |
| --- | --- |
| Read the archive again, or forget it (GM-01) | Every Archive read, Move, and scan table.<br>• Also `contact` with its addresses, `tell_pick`, and the IMAP copy's progress<br>• `takeout_file` rows go back to chosen<br>• While Gmail over IMAP is connected: only contacts, calendars, and filters<br>• After a Gmail disconnect: the Gmail account and folders too |
| Add a file after the read (D-GM-152) | Nothing: what it holds is added to what was read |
| Replace the mail (D-GM-152, D-GM-166) | The old export's files off core's list, then everything a read again clears |
| Connect Gmail over IMAP when the archive was the source (GM-26) | The same as forgetting the archive |
| Disconnect Gmail | The keychain password only; what was read stays |
| Scan again (GM-13) | The archive's `service_scan` rows, with their domains, addresses, and kinds by cascade, and `scan_progress`. Then the prune below |
| Prune, when a scan finishes or the archive is forgotten | Each `service` row with nothing left on it:<br>• no scan facts, not added, not proposed<br>• to do, with no category or place<br>• no row in any table that cascades from it |
| Sign in the new mailbox | The watch's problem and read point (D-GM-140).<br>• A different user: `imap_folder` and `imap_progress` too |
| Disconnect the new mailbox | The keychain password, `imap_account`, `imap_folder`, `imap_progress`. Copied mail stays there |
| Save an item again | That item's `move_item` and `move_check`, and the mail checkpoint |
| Remove an added service (GM-32) | Its `service` row, and by cascade every row of it, the Guides tab's included (SEC-100) |
| Remove a task the user added (GM-31) | Its `own_task` row, and by cascade its own guide, found guide, and flag |
| Use our guide | That tab's `own_guide` row |
| Discard found guides (GM-38.12) | Those `found_guide` rows, and nothing else |
| A Suggest categories run finishes, or the next starts (SEC-117) | Every `suggest_run_service` row |
| Back to the suggested order (GM-15) | `category_rank`, and every `service.position` set back to null |
| Unpick contacts, or finish without telling | Those `tell_pick` rows |
| "I turned it off" (GM-11) | `forward_state` |
| Backup back to not started | `finish_backup` |
| Delete data (APP-08), or uninstall (APP-07) | Delete data removes the plugin's folder, so this whole file. Both remove its keychain entries |

- **What stays after a clear.** Forgetting the archive keeps `tell_result`, `tell_message`, `tell_done`, `new_address`, `forward_state`, the Finish tables, and every `service` row the user set something on. Their rows describe what the user did, not what was read.

## Migrations

One starting migration, `plugins/uplink/backend/migrations/0001-schema.sql`, made before the first release (FREE-START, D-APP-084). No code moves the old schema's rows: Ken deletes the data folder once and reseeds.

- **Since.**
  - `0002-gmail-read-place.sql` (38s, PERF-038, PERF-055) adds two tables, so no row is copied. `0003-own-guide-proposal.sql` adds `own_guide.proposal_saved_at`.
  - `0004-wrote-team.sql` (CH-40) widens `service_kind`'s check for `wrote-team`, rebuilding it with its rows copied, so no checklist row loses its kinds before a rescan.
  - `0005-merged-parts.sql` (CH-41) adds `service.merged_into_id` and `is_kept_apart`, and `0006-merge-older-store.sql` merges a store scanned before it.
  - `0007-category-suggestion.sql` (CH-42) adds `category_suggestion`, `0008-guide-task-pick.sql` (CH-45) `guide_task_pick`, `0009-suggest-run.sql` (CH-56) `suggest_run_service`, and `0010-suggest-run-shown.sql` (CH-60) its shown name and domains.
- **How they run.** `build.rs` compiles them into the binary, and core runs them with `rusqlite_migration` when it opens the file. DATA-MIGRATE holds in full: a test in `migrations.rs` holds the fingerprint of each released migration.

- **A large table.** `gmail_imap_message`, `takeout_domain`, `contact`, and the scan facts are refilled from the source by the next read or scan, so a later migration that changes them can empty them instead of copying them.
