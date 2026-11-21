# Uplink: data model

What Uplink keeps, how it is shaped, and what removes it (D-GM-169). It describes the schema at HEAD, from `plugins/uplink/backend/migrations/` and the code that reads and writes it.

## Where it lives

One SQLite file per plugin, owned by core and opened for Uplink alone.

- **The file.** `plugins/uplink/plugin.sqlite` in the app's data folder, through rusqlite with bundled SQLite.
  - One file per plugin, so deleting its data removes it whole, and a backup snapshots it alone.
  - Core opens it with WAL, foreign keys on, and `secure_delete` on, so a deleted row is overwritten.
  - Core hears every write through SQLite's hooks, and open pages refetch (D-APP-081).
- **Who reads it.** Only Uplink's backend, through its `PluginContext`.
  - Core reads one table, `journey`, through the plugin API (APP-09).
  - Core backs the file up, restores it, and moves it with the data folder.
- **What is not in it.**
  - Credentials: they are in the OS keychain (see Sensitive data).
  - Mail bodies: mail is read from the archive or Gmail each time it is needed.
  - The service catalog and the provider list: they ship in `plugins/uplink/data/`.
  - Saved mail, contacts, and calendar files: they go to save targets the user picked.
- **Core's tables.** The picked archive, save targets, hosts, and jobs are in core's `app.sqlite`, such as `approved_file`, in the [app data model](../../app/data-model.md). They are in the [app architecture](../../app/architecture.md#data-on-disk), not here.

## Entities

No table has a foreign key. Tables link by matching keys, and the code keeps them in step.

```mermaid
erDiagram
  found_service ||--o| service_status : organization
  added_service ||--o| service_status : organization
  watch_proposal ||--o| service_status : organization
  found_service ||--o| service_placement : organization
  found_service ||--o| service_rank : organization
  found_service ||--o{ own_task : organization
  found_service ||--o{ own_guide : organization
  own_task ||--o| own_guide : task
  found_service ||--o{ found_guide : organization
  own_task ||--o| found_guide : task
  found_guide ||--o| guide_flag : "organization, task"
  found_service ||--o{ checked_guide : organization
  guide_run ||--|{ guide_run_service : run
  guide_run ||--o{ found_guide : run
  found_service ||--o| guide_tick : organization
  found_service ||--o| guide_check_tick : organization
  found_service ||--o| guide_delete_ask : organization
  contact ||--o{ tell_pick : email
  contact ||--o{ tell_result : email
  move_item ||--o| move_check : item
  gmail_imap_folder ||--o| imap_folder : "name, gmail"
```

The diagram draws `found_service` for any checklist row. A row's key, `organization`, is one of three kinds.

- **A scanned row** is a `found_service` row, keyed by the organization's domain.
- **An added row** is an `added_service` row, keyed `added:<name>` (GM-32). A domain has no colon, so the two never meet.
- **An accepted proposal** is a `watch_proposal` row in state `accepted` (GM-21).

Each table, by the part of the journey that writes it:

- **Journey and provider.**
  - `journey`: one row, whether the journey is in progress or finished (APP-09).
  - `provider_pick`: one row, the provider the user picked (GM-04).
  - `new_address`: one row, the new address and the provider it was typed for (GM-06).
- **Archive and Gmail read** (GM-01, GM-02, GM-26).
  - `takeout_file`: each Takeout file the user chose, by core's entry: what it holds, and whether it was read (D-GM-149).
  - `takeout_mail_export`: one row, the export the read mail came from (D-GM-151).
  - `takeout_refused`: why the files last added were refused, until the next add, removal, or read.
  - `takeout_progress`: one row, the messages read before a pause.
  - `takeout_domain`: each sender domain read, kept so a resume or a file added later adds to them (D-GM-152).
  - `takeout_summary`: one row, the read's totals. Its presence marks the read finished.
  - `takeout_folder_set`: each set of folders a message is in, and how many messages (GM-07).
  - `takeout_calendar`: each calendar file and its event count (GM-09).
  - `takeout_filter_file`: one row, whether the archive held a filter file (GM-12).
  - `takeout_filter`: each Gmail filter, as two plain lines (GM-12).
  - `takeout_owner`: one row, the user's own Gmail address (GM-19).
  - `contact`: each contact card, a name and its addresses (GM-19).
  - `archive_extras`: one row while an archive was added beside Gmail over IMAP.
  - `gmail_imap_account`: one row, the Gmail login, while Gmail over IMAP is the mail source.
  - `gmail_imap_folder`: each Gmail folder and its message count, in the server's order.
  - `gmail_imap_message`: each distinct Gmail message and its labels, for the scan and the copy.
- **Checklist** (GM-13 to GM-18, GM-31, GM-32).
  - `scan_progress`: one row, the messages scanned and whether the scan finished.
  - `found_service`: each organization the scan found, one checklist row.
  - `added_service`: each service the user added by name.
  - `service_status`: the status the user set on a row (GM-17).
  - `service_placement`: the category the user moved a row to (GM-14).
  - `category_rank`: the user's order of the categories (GM-15).
  - `service_rank`: the user's order of rows inside a category (GM-15).
  - `own_task`: a task tab the user added to a row (GM-31).
  - `own_guide`: the user's own guide on one tab of a row (GM-31).
- **Guides tab** (GM-35 to GM-41).
  - `guide_run`: each find or check run, with its cap and spend (GM-37, GM-39).
  - `guide_run_service`: each service in a run, its state and cost.
  - `found_guide`: the guide a run found for one task of a row (GM-38).
  - `checked_guide`: the date and sources a check gave our shipped guide (GM-39).
  - `guide_flag`: a flag the user put on a guide, with an optional reason (GM-39).
  - `guide_tick`: Find new's ticks, once the user changed one (GM-36.3).
  - `guide_check_tick`: Check existing's ticks, kept apart from Find new's (GM-39).
  - `guide_delete_ask`: rows whose Find new also asks Delete account (GM-36.4).
- **Move** (GM-07 to GM-12).
  - `move_choice`: each folder or calendar the user ticked or unticked.
  - `move_item`: each saved file, mail, contacts, or calendar, and how it stands.
  - `move_mail_progress`: one row, the mail save's last checkpoint.
  - `move_check`: each item's count typed from the provider, and whether a difference was accepted (GM-10).
  - `imap_account`: one row, the new mailbox's login for the copy, and its provider.
  - `imap_folder`: each Gmail folder in the IMAP copy, where it goes, and how it stands.
  - `imap_progress`: one row, how far the copy's pass got.
  - `review_mark`: the user's mark on a filter or a label (GM-12).
  - `forward_state`: one row, what the user said they did about forwarding (GM-11).
- **Tell contacts** (GM-19, GM-20, GM-30).
  - `tell_pick`: each address the user picked to tell.
  - `tell_message`: one row, the subject and body, and whether the assistant drafted the body.
  - `tell_result`: each person's result: sent, failed, or told by hand.
  - `tell_done`: one row once the user finished without telling anyone.
- **Finish** (GM-21 to GM-23).
  - `watch_proposal`: each new sender the mailbox watch proposed, and its state (GM-21).
  - `watch_state`: one row, the watch's last check, and where its Inbox read got to (D-GM-140).
  - `finish_backup`: one row, the final backup done or skipped, and the day (GM-22).
  - `finish_retire`: one row, Gmail kept dormant or deleted, and the day (GM-23).

## Tables

Types are SQLite's. A flag is an INTEGER, 0 or 1. A day is text, `YYYY-MM-DD` in the user's zone. A list is comma-joined text unless its row says otherwise.

### journey

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| id | INTEGER | no | primary key, check id = 1 | One row |
| status | TEXT | no | | `in-progress` or `finished`. No row is not started |

### provider_pick

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| id | INTEGER | no | primary key, check id = 1 | One row |
| provider_id | TEXT | no | | An id in `providers.toml`. One no longer listed reads as no pick |

### new_address

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| id | INTEGER | no | primary key, check id = 1 | One row |
| address | TEXT | no | | The new address the user typed |
| provider_id | TEXT | no | | The provider picked when it was typed |

### takeout_file

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| entry | INTEGER | no | primary key | Core's entry for the chosen file, never used again for another |
| kinds | TEXT | yes | | A list of `mail`, `contacts`, `calendars`. NULL until known: a `.tgz` is known once read |
| state | TEXT | no | | `chosen`, `read`, or `replace`: another export's mail, waiting on the user |

The chosen files' paths and names are core's, in its `approved_file`; Uplink keeps only its id, the entry. A row core no longer lists is dropped at the next add.

### takeout_mail_export

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| id | INTEGER | no | primary key, check id = 1 | One row once the read found mail |
| export | TEXT | no | | The export's name, such as `takeout-<stamp>` |

### takeout_refused

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| n | INTEGER | no | primary key | Order shown |
| line | TEXT | no | | The refused file's name and why |

### takeout_progress

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| id | INTEGER | no | primary key, check id = 1 | One row, only while a read is paused |
| messages | INTEGER | no | | Messages already read, skipped on resume |

### takeout_domain

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| domain | TEXT | no | primary key | A sender's domain, read so far |

### takeout_summary

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| id | INTEGER | no | primary key, check id = 1 | One row, from the archive or from Gmail over IMAP |
| messages | INTEGER | no | | Distinct messages |
| mailbox_bytes | INTEGER | no | | The mail's size in bytes |
| contacts | INTEGER | no | | Contact cards |
| calendars | INTEGER | no | | Calendar files |
| service_estimate | INTEGER | no | | Distinct sender domains, the GM-02 estimate |
| missing | TEXT | no | | A list of `mail`, `contacts`, `calendars` the source lacked |

### takeout_folder_set

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| folders | TEXT | no | primary key | Folder names joined by U+001F |
| messages | INTEGER | no | | Messages in exactly that set |

### takeout_calendar

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| name | TEXT | no | primary key | The calendar file's name |
| events | INTEGER | no | | Its event count |

### takeout_filter_file

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| id | INTEGER | no | primary key, check id = 1 | One row once an archive was read |
| present | INTEGER | no | | The archive held a filter file |

### takeout_filter

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| n | INTEGER | no | primary key | Its place in the file |
| criteria | TEXT | no | | What it matches, such as `From alerts@…` |
| action | TEXT | no | | What it does, such as `Skip the Inbox, label News` |
| forwards | INTEGER | no | | It forwards mail somewhere |

### takeout_owner

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| id | INTEGER | no | primary key, check id = 1 | One row |
| address | TEXT | no | | The most common Delivered-To, then To; or the Gmail login, lower case |

### contact

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| n | INTEGER | no | primary key | Its place in the contacts file |
| name | TEXT | no | | The card's name |
| emails | TEXT | no | | Up to 100 addresses, one per line |

### archive_extras

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| id | INTEGER | no | primary key, check id = 1 | The row's presence is the whole fact |

### gmail_imap_account

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| id | INTEGER | no | primary key, check id = 1 | One row. Present means mail comes from Gmail |
| user | TEXT | no | | The Gmail login |

### gmail_imap_folder

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| n | INTEGER | no | primary key | The server's order |
| name | TEXT | no | | The folder's name on the server |
| count | INTEGER | no | | Messages, from the last count |

### gmail_imap_message

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| id | TEXT | no | primary key | The Message-ID, or `<no-id:folder:uid>` |
| labels | TEXT | no | | Its labels in `X-Gmail-Labels` form, with `Unread` |

### scan_progress

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| id | INTEGER | no | primary key, check id = 1 | One row |
| messages | INTEGER | no | | Messages scanned |
| finished | INTEGER | no | | The scan reached the end |

### found_service

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| organization | TEXT | no | primary key | The organization's domain |
| name | TEXT | no | | The best display name seen, up to 200 characters |
| name_rank | INTEGER | no | | How good that name is; a higher one replaces it |
| count | INTEGER | no | | Messages from it |
| earliest | TEXT | yes | | The first day seen |
| latest | TEXT | yes | | The last day seen |
| kinds | TEXT | no | | A list of mail kinds, such as `invoice` |
| domains | TEXT | no | default '' | A list of the sending domains seen |
| addresses | TEXT | no | default '' | A list of the service addresses seen |
| unsubscribe | TEXT | yes | | The newest List-Unsubscribe link (GM-16) |
| unsubscribe_date | TEXT | yes | | That mail's day |
| unsubscribe_at | INTEGER | yes | | That mail's instant, Unix seconds. Empty for a link kept before chunk 38j3 (GM-16.17) |
| unsubscribe_off_site | INTEGER | no | default 0 | The link is off the service's site (GM-16.17) |

### added_service

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| organization | TEXT | no | primary key | `added:` and the name in lower case |
| name | TEXT | no | | The name as typed. The rowid is the order added |

### service_status

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| organization | TEXT | no | primary key | A checklist row's key |
| status | TEXT | no | | `todo`, `done`, `skipped`, `delete-account`, or `unsubscribe`. No row is to do |

### service_placement

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| organization | TEXT | no | primary key | A checklist row's key |
| category | TEXT | no | | A category id, such as `finance`. It wins over the catalog |

### category_rank

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| category | TEXT | no | primary key | A category id |
| position | INTEGER | no | | Its place in the user's order |

### service_rank

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| organization | TEXT | no | primary key | A checklist row's key |
| position | INTEGER | no | | Its place inside its category |

### own_task

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| organization | TEXT | no | primary key with id | A checklist row's key |
| id | TEXT | no | primary key with organization | `own-<n>` |
| name | TEXT | no | | The tab's name, unique on its row, ignoring case |
| position | INTEGER | no | | Its place after our four tabs |

### own_guide

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| organization | TEXT | no | primary key with task | A checklist row's key |
| task | TEXT | no | primary key with organization | A built-in task id, such as `change-email`, or `own-<n>` |
| guide | TEXT | no | | JSON: sections with any sources, or one pasted note |
| ours_fingerprint | TEXT | no | | FNV-1a of our sections when saved, for "Our guide was updated" |

### guide_run

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| id | INTEGER | no | primary key | The run's number; the highest is the latest |
| started | TEXT | no | | The day it started |
| cap_cents | INTEGER | no | | The cap the user set, $0.10 to $100 (D-GM-120) |
| spent_micros | INTEGER | no | default 0 | Spend so far, in millionths of a dollar |
| state | TEXT | no | | `running`, `finished`, `at-cap`, `stopped`, or `refused` |
| said | TEXT | yes | | Claude's own words when it refused the account |
| stop_asked | INTEGER | no | default 0 | The user pressed Stop |
| kind | TEXT | no | default 'find' | `find` or `check` |
| seen | INTEGER | no | default 0 | The user saw its summary (ERR-069) |

### guide_run_service

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| run | INTEGER | no | primary key with organization | A `guide_run` id |
| organization | TEXT | no | primary key with run | A checklist row's key |
| position | INTEGER | no | | Its place in the run |
| state | TEXT | no | | `waiting`, `searching`, `done`, `left-out`, or `failed` |
| reason | TEXT | yes | | Why it was left out or failed |
| estimate_cents | INTEGER | no | | Its estimate when the run started (D-GM-073) |
| cost_micros | INTEGER | no | default 0 | What it cost, in millionths of a dollar |

### found_guide

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| organization | TEXT | no | primary key with task | A checklist row's key |
| task | TEXT | no | primary key with organization | A built-in task id or `own-<n>` |
| guide | TEXT | no | | JSON: covered, with sections and sources, or not covered. Over 262,144 bytes is refused on read (GM-37.18) |
| run | INTEGER | no | | The `guide_run` that found it |
| found | TEXT | no | | The day it was found |
| checked | TEXT | yes | | The day the user checked it; empty until then |

### checked_guide

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| organization | TEXT | no | primary key with task | A checklist row's key |
| task | TEXT | no | primary key with organization | A built-in task id |
| checked | TEXT | no | | The day a check still matched our guide |
| sources | TEXT | no | | JSON: the sources that check read |

### guide_flag

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| organization | TEXT | no | primary key with task | A checklist row's key |
| task | TEXT | no | primary key with organization | A task id |
| which | TEXT | no | | `ours` or `found`, never the user's own (GM-39.10) |
| reason | TEXT | yes | | The user's reason, up to 500 characters, never sent (D-GM-128) |
| flagged | TEXT | no | | The day it was flagged |

### guide_tick

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| organization | TEXT | no | primary key | A checklist row's key |
| ticked | INTEGER | no | | Ticked in Find new. Empty table means the default ticks |

### guide_check_tick

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| organization | TEXT | no | primary key | A checklist row's key |
| ticked | INTEGER | no | | Ticked in Check existing. Empty table means the default ticks |

### guide_delete_ask

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| organization | TEXT | no | primary key | A row whose fetch also asks Delete account |

### move_choice

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| kind | TEXT | no | primary key with name | `folder` or `calendar` |
| name | TEXT | no | primary key with kind | The folder or calendar name |
| included | INTEGER | no | | Ticked. No row is the default tick |

### move_item

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| item | TEXT | no | primary key | `mail`, `contacts`, or `calendar` |
| state | TEXT | no | | `saved`, `imported`, or `skipped`. No row is not started |
| saved | INTEGER | no | | How many were saved |
| provider_id | TEXT | yes | | The provider picked when the user said it was imported |

### move_mail_progress

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| id | INTEGER | no | primary key, check id = 1 | One row, while the mail save runs or is paused |
| seen | INTEGER | no | | Messages passed |
| written | INTEGER | no | | Messages written |
| bytes | INTEGER | no | | The file's length at the checkpoint, to trim to on resume |

### move_check

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| item | TEXT | no | primary key | `mail`, `contacts`, or `calendar` |
| typed | INTEGER | yes | | The count the user typed from the provider |
| accepted | INTEGER | no | | The user accepted a difference |

### imap_account

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| id | INTEGER | no | primary key, check id = 1 | One row while signed in |
| user | TEXT | no | | The new mailbox's login |
| provider_id | TEXT | yes | | The provider the copy went to (GM-04.7) |

### imap_folder

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| gmail | TEXT | no | primary key | The Gmail folder's name |
| dest | TEXT | no | | The folder on the new side; empty until worked out |
| new_folder | INTEGER | no | | The copy makes that folder |
| state | TEXT | no | | `pending`, `copying`, `copied`, `failed`, or `left-out` |
| copied | INTEGER | no | | Messages copied |
| turned_away | INTEGER | no | | Messages the server would not take |
| message | TEXT | no | | What to tell the user, or '' |
| counted | INTEGER | yes | | The last count read on the new side (GM-10) |
| accepted | INTEGER | no | | The user accepted a difference |

### imap_progress

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| id | INTEGER | no | primary key, check id = 1 | One row |
| seen | INTEGER | no | | Messages the copy's pass has visited |

### review_mark

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| kind | TEXT | no | primary key with key | `filter` or `label` |
| key | TEXT | no | primary key with kind | A filter's lines, or a label's name |
| mark | TEXT | no | | `recreate` or `ignore`. No row is unmarked |

### forward_state

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| id | INTEGER | no | primary key, check id = 1 | One row. "I turned it off" deletes it |
| added | INTEGER | no | | The user added the forwarding address |
| confirmed | INTEGER | no | | The user confirmed it |
| turned_on | INTEGER | no | | The user turned forwarding on |
| keep_copy | INTEGER | no | | Gmail keeps a copy |

### tell_pick

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| email | TEXT | no | primary key | A picked address, lower case |

### tell_message

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| id | INTEGER | no | primary key, check id = 1 | One row, once the user edits. No row is the template |
| subject | TEXT | no | | The subject |
| body | TEXT | no | | The body |
| drafted | INTEGER | no | default 0 | The assistant drafted the body (GM-30) |

### tell_result

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| email | TEXT | no | primary key | The address, lower case |
| name | TEXT | no | | The name sent to; '' when told by hand |
| state | TEXT | no | | `sent`, `failed`, or `told` |
| message | TEXT | no | | Why it failed, or '' |

### tell_done

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| id | INTEGER | no | primary key, check id = 1 | One row |
| nobody | INTEGER | no | | The user finished without telling anyone (GM-19) |

### watch_proposal

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| organization | TEXT | no | primary key | The sender's organization domain |
| name | TEXT | no | | Its display name |
| count | INTEGER | no | | Messages seen |
| earliest | TEXT | yes | | The first day seen |
| latest | TEXT | yes | | The last day seen |
| kinds | TEXT | no | | A list of mail kinds |
| domains | TEXT | no | | A list of the sending domains |
| addresses | TEXT | no | | A list of the service addresses |
| state | TEXT | no | | `pending`, `accepted`, or `dismissed`. An accepted one stays accepted |

### watch_state

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| id | INTEGER | no | primary key, check id = 1 | One row |
| stopped | INTEGER | no | | The user stopped the watch |
| checked | TEXT | yes | | The last check, `YYYY-MM-DD HH:MM` local |
| forwarded | INTEGER | no | | Forwarded messages counted so far |
| problem | TEXT | yes | | `refused` or `unreachable`, from the last check |
| archive_read | TEXT | yes | | The day a newer Takeout was read |
| inbox_validity | INTEGER | yes | | The Inbox's UIDVALIDITY at the last read (D-GM-140) |
| inbox_last_uid | INTEGER | yes | | The last UID read; the next check reads past it (D-GM-140) |

### finish_backup

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| id | INTEGER | no | primary key, check id = 1 | One row. No row is not started |
| state | TEXT | no | | `done` or `skipped` |
| day | TEXT | no | | The day it was set |

### finish_retire

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| id | INTEGER | no | primary key, check id = 1 | One row. Setting it finishes the journey |
| choice | TEXT | no | | `dormant` or `deleted` |
| day | TEXT | no | | The day it was set |

## Indexes

Each query a hot path in [hot-paths.md](../../app/hot-paths.md) runs, and the index it uses. Uplink has no index of its own: each lookup uses a primary key, and the rest read a whole small table.

| Query | Index | Hot path |
| --- | --- | --- |
| Resume a paused read: `takeout_progress` and every `takeout_domain` | Whole reads; none needed | Takeout read |
| A pause saves the progress, domains, and folder sets in one commit (ERR-074) | Whole tables replaced; none needed | Takeout read |
| Save the scan: empty `found_service`, then one prepared insert per organization (PERF-031) | Primary key on `organization` | Scan and grouping |
| The scan and the copy read every `gmail_imap_message` | Whole read, by design; none needed | Scan and grouping; Copy and save |
| Save a Gmail read: empty `gmail_imap_message`, then one prepared insert per message (PERF-041) | Primary key on `id` | IMAP read |
| A copy checkpoint updates one `imap_folder` and `imap_progress` | Primary keys on `gmail` and `id` | Copy and save |
| A save checkpoint every 64 messages writes `move_mail_progress` | Primary key on `id` | Copy and save |
| Open Accounts: every row of the checklist tables, up to 600 each | Whole reads; none needed | Checklist and its commands |
| A status, a category move, or a reorder writes one row | Primary key on `organization` | Checklist and its commands |
| The Guides tab lists: every `found_guide`, joined to `own_task` | `own_task` primary key (organization, id) | Guides tab lists and runs |
| One row's found guides: `found_guide` by organization | `found_guide` primary key, its first column | Guides tab lists and runs |
| A run's services: `guide_run_service` by run, in position order | Primary key (run, organization), its first column | Guides tab lists and runs |
| The cost average reads every `guide_run_service` row that is `done` | None: a whole read, once per run start (D-GM-073) | Guides tab lists and runs |
| Open the file and run any new migration | None | Startup |

- **Not on a hot path.** Removing an added service deletes its `guide_run_service` rows by organization alone, which the primary key does not lead with. It reads the whole table, once per remove.

## Sensitive data

Each field that is personal or secret, from the [threat model](../../app/threat-model.md). The whole file sits in the data folder, readable only by the user.

The common rules, which every row below shares:

- **Plain in the file.** Nothing here is encrypted at rest. A backup encrypts the file with the user's passphrase.
- **Deleted for real.** `secure_delete` overwrites a deleted row. Core sets it for every plugin's file.
- **Never in a log.** Personal data is not logged (SEC-STORE).

| Field | Why it is sensitive | How it is kept |
| --- | --- | --- |
| Gmail password | A secret: the Gmail app password | Keychain only, key `gmail-imap-password`, tied to host `gmail-imap` |
| New mailbox password | A secret: signs in to copy, send, and watch | Keychain only, key `new-mailbox-password`, tied to host `new-mailbox-imap` |
| `takeout_owner.address`, `gmail_imap_account.user` | The owner's Gmail address | Plain. Fills the template and finds forwarded mail |
| `new_address.address`, `imap_account.user` | The owner's new address and login | Plain |
| `contact.name`, `contact.emails` | Other people's names and addresses | Plain. Not in the checklist export or the hand-over |
| `tell_pick.email`, `tell_result.email`, `tell_result.name` | Other people's addresses and names | Plain. Sent only as the user's own message |
| `tell_message.subject`, `tell_message.body` | The user's own words, with both addresses | Plain. Sent only on the GM-20 confirmation |
| `found_service`, `added_service`, `watch_proposal`, `service_status` | The services someone uses: their bank, their care | Plain. The hand-over sends only names and domains (GM-33) |
| `found_service.addresses`, `watch_proposal.addresses` | Service addresses that wrote to the user | Plain. Never in the export (GM-27) |
| `found_service.unsubscribe` | A link that can carry the user's own token | Plain. Never exported or handed over (GM-16) |
| `takeout_domain`, `takeout_folder_set.folders`, `gmail_imap_message` | Who wrote, label names, and Message-IDs | Plain, until the archive is forgotten |
| `takeout_filter.criteria`, `takeout_filter.action`, `review_mark.key` | Filters can name people and forwarding addresses | Plain, until a new archive |
| `own_guide.guide` | The user's own notes | Plain. In the export, marked as theirs |
| `guide_flag.reason` | The user's own words about a guide | Plain, up to 500 characters. Never sent (D-GM-128) |

- **No keychain reference is stored here.** The two keys are constants in the code. Core keeps the list of keys a plugin set, in `app.sqlite`, so it can delete them.
- **Mail never reaches Claude.** A guide run sends only a service's name, domains, category, and tasks (SEC-MIN).

## Keeping and deleting

Nothing here expires on a timer. A row stays until a user action replaces or clears it, or the plugin's data is deleted.

- **How long.**
  - The checklist the user shaped stays across a rescan, a restart, an update, and a backup (GM-17, GM-18, GM-31).
  - That is `service_status`, `service_placement`, `service_rank`, `category_rank`, `added_service`, `own_task`, and `own_guide`.
  - What was read stays until a new source replaces it: the archive tables, `contact`, the Gmail tables, and `found_service`.
  - `guide_run` and `guide_run_service` are kept for every run, for the summary, Review, and the cost average.
  - `watch_proposal` rows are kept in every state, so a dismissed sender stays dismissed.
- **Deleting.**
  - Plugin data comes off only as the whole file, through core's uninstall and delete-data paths.
  - Each action below lists what it takes with it.

| Action | What it deletes | Code |
| --- | --- | --- |
| Read the archive again, or forget it (GM-01) | Every archive, scan, and move table, `contact`, `tell_pick`, and the IMAP copy's progress.<br>• `takeout_file` rows go back to chosen<br>• Forgetting drops core's list, and those rows at the next add<br>• While Gmail over IMAP is connected: only contacts, calendars, and filters<br>• After a Gmail disconnect: the Gmail account and folders too | `takeout::clear`, `clear_all`, `clear_extras` |
| Add a file after the read (D-GM-152) | Nothing: what it holds is added to what was read | `takeout::read` |
| Replace the mail (D-GM-152, D-GM-166) | The old export's files off core's list, then everything a read again clears | `chosen::replace_mail_steps` |
| Connect Gmail over IMAP when the archive was the source (GM-26) | The same as forgetting the archive, through `clear_all` | `gmail_imap::connect` |
| Disconnect Gmail | The keychain password only; what was read stays | `gmail_imap::disconnect` |
| Scan again (GM-13) | `found_service` and `scan_progress`. A category or reorder the user set stays | `scan::clear` |
| Sign in the new mailbox | Any sign-in: the watch's problem and read point (D-GM-140).<br>• A different user: `imap_folder` and `imap_progress` too | `copy::connect` |
| Disconnect the new mailbox | The keychain password, `imap_account`, `imap_folder`, `imap_progress`. Copied mail stays there | `copy::disconnect` |
| Save an item again | That item's `move_item` and `move_check`, and the mail checkpoint | `moving::begin_save` |
| Remove an added service (GM-32) | The row in each per-service table, including the Guides tab's (SEC-100) | `checklist::remove_service` |
| Remove a task the user added (GM-31) | Its `own_task`, `own_guide`, and `found_guide` rows | `guide::remove_task` |
| Use our guide | That tab's `own_guide` row | `guide::clear_guide` |
| Discard found guides (GM-38.12) | Those `found_guide` rows, and nothing else | `guide_store::found::discard` |
| Back to the suggested order (GM-15) | `category_rank` and `service_rank` | `placement::reset_order` |
| Unpick contacts, or finish without telling | Those `tell_pick` rows | `tell::pick`, `finish_without` |
| "I turned it off" (GM-11) | `forward_state` | `review::forward_step` |
| Backup back to not started | `finish_backup` | `finish::set_backup` |
| Delete data (APP-08), or uninstall (APP-07) | Delete data removes the plugin's folder, so this whole file. Both remove its keychain entries | core |

- **What stays after a clear.** Forgetting the archive keeps `tell_result`, `tell_message`, `tell_done`, `new_address`, `forward_state`, and the Finish tables. Their rows describe what the user did, not what was read.
- **Orphans by design.** A row's status, category, and own guide outlive its `found_service` row. The next scan of the same organization picks them up.

## Migrations

How the schema changes, and how a change stays safe for a file already in use.

- **How they run.** Numbered SQL files in `plugins/uplink/backend/migrations/`, from `0001-journey.sql` to `0027-takeout-files.sql`.
  - `build.rs` compiles them into the binary in number order.
  - Core runs any new ones with `rusqlite_migration` when it opens the file, at the first launch after an update (APP-05).
- **Released ones never change.** A test in `migrations.rs` holds a fingerprint of each released migration. A change is a new file at the end, and its fingerprint joins the list.
- **Data moves in SQL.** A migration that reshapes a table copies its rows in the same file.
  - `0003` moved the pick from `provider_choice` to `provider_pick`, and dropped the old table.
  - `0019` rebuilt `own_guide` with a task key, as `change-email`.
  - `0021` filled `imap_account.provider_id` from the pick.
- **A large table.** The large ones are `gmail_imap_message`, up to 250,000 rows, and `contact`, `found_service`, and `takeout_domain`.
  - A change adds a column with a constant default, as `0020`, `0022`, and `0026` did. SQLite does that without copying the table.
  - These tables are refilled from the source by the next read or scan, so a migration never has to rewrite them.
