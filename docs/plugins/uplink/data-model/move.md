# Uplink data model: Move

What the user moves to the new provider and how it stands: the folders and calendars ticked, each saved file, the IMAP copy, the counts the user checked, and the review of filters, labels, and forwarding (GM-07 to GM-12). Part of [Uplink's data model](../data-model.md). Its SQL is in `plugins/uplink/backend/src/moving/store.rs`.

The tables stand alone, keyed by what they describe: an item (`mail`, `contacts`, `calendar`), a folder's name, or a filter or label. A Gmail folder in `imap_folder` is named as the archive or Gmail names it, with no foreign key, since a read replaces those rows and the copy's progress must outlive it.

## move_choice

A folder or calendar the user ticked or unticked. No row: the default tick.

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| kind | text | no | check in ('folder', 'calendar') | |
| name | text | no | check (name <> '') | The folder or calendar name |
| is_included | integer | no | default 1 | |

Primary key (kind, name).

## move_item

A saved file of mail, contacts, or calendars, and how it stands. No row: not started.

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| item | text | no | primary key, check in ('mail', 'contacts', 'calendar') | |
| state | text | no | check in ('saved', 'imported', 'skipped') | |
| saved_count | integer | no | check >= 0 | How many were saved |
| provider_slug | text | yes | | The provider picked when the user said it was imported. Null: not imported |

## move_check

The count the user typed from the provider for an item, and whether they accepted a difference (GM-10). Kept apart from move_item, since a count can be typed before the item's row exists.

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| item | text | no | primary key, check in ('mail', 'contacts', 'calendar') | |
| typed_count | integer | yes | check >= 0 | Null: cleared |
| is_difference_accepted | integer | no | default 0 | |

## imap_folder

A Gmail folder in the IMAP copy, where it goes, and how it stands.

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| gmail_folder | text | no | primary key | The Gmail folder's name |
| dest_folder | text | no | | The folder on the new side; '' until worked out |
| is_new_folder | integer | no | default 0 | The copy makes that folder |
| state | text | no | check in ('pending', 'copying', 'copied', 'failed', 'left-out') | |
| copied_count | integer | no | default 0, check >= 0 | |
| turned_away_count | integer | no | default 0, check >= 0 | Messages the server would not take |
| note | text | no | default '' | What to tell the user |
| server_count | integer | yes | check >= 0 | The last count read on the new side (GM-10). Null: not counted |
| is_difference_accepted | integer | no | default 0 | |

## review_mark

The user's mark on a filter or a label (GM-12). No row: unmarked.

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| kind | text | no | check in ('filter', 'label') | |
| name | text | no | check (name <> '') | A filter's two lines, or a label's name |
| mark | text | no | check in ('recreate', 'ignore') | |

Primary key (kind, name).

## Single rows

Each table holds one row, `id integer primary key`, named check `check_<table>_one_row` (id = 1).

| Table | What its one row says | Fields, each with its type, null, and default |
| --- | --- | --- |
| move_mail_progress | The mail save's last checkpoint, while it runs or is paused | seen_count integer, not null, check >= 0: messages passed<br>• written_count integer, not null, check >= 0<br>• file_bytes integer, not null, check >= 0: the length to trim to |
| imap_account | The new mailbox's login for the copy, while signed in | username text, not null, check (username <> '')<br>• provider_slug text, null: the provider the copy went to (GM-04.7) |
| imap_progress | How far the copy's pass got | seen_count integer, not null, check >= 0 |
| forward_state | What the user said they did about forwarding (GM-11). "I turned it off" deletes it | Four flags, integer, not null, default 0:<br>• is_address_added, is_confirmed<br>• is_turned_on, is_copy_kept |
