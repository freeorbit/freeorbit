# Uplink data model: Archive read

The Takeout files the user chose, and what reading them found: the mail's totals and folders, calendars, filters, the owner's address, and contacts (GM-01, GM-02, GM-07, GM-09, GM-12, GM-19). Part of [Uplink's data model](../data-model.md). Its SQL is in `plugins/uplink/backend/src/takeout/store.rs`.

A read again, or forgetting the archive, empties this part, except that `takeout_file` rows go back to `chosen`.

```mermaid
erDiagram
  contact ||--|{ contact_email : "reached at"
```

The other tables stand alone: each holds one kind of thing the read found.

## takeout_file

A Takeout file the user chose, by core's id for it: what it holds, and whether it was read (D-GM-149). Its path and name are core's, in `approved_file`.

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| approved_file_id | integer | no | primary key | Core's `approved_file.id`, never used again for another file. No foreign key: core's file (FREE-FILE) |
| is_known | integer | no | default 0 | What it holds is known. A `.tgz` is known once read |
| has_mail | integer | no | default 0 | |
| has_contacts | integer | no | default 0 | |
| has_calendars | integer | no | default 0 | Check `check_takeout_file_known`: the three are 0 until is_known |
| state | text | no | default 'chosen', check in ('chosen', 'read', 'replace', 'replacing', 'retired') | One enum in the code (MOD-256):<br>• chosen: not read yet<br>• read: read<br>• replace: another export's mail, waiting on the user<br>• replacing: that file, being read<br>• retired: the old export's file, off core's list once the new mail is read |

## takeout_refused

Why a file the user last added was refused, until the next add, removal, or read. Shown in id order.

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| id | integer | no | primary key | |
| line | text | no | check (line <> '') | The file's name and why |

## takeout_domain

A sender's domain the read saw, kept so a resume or a file added later adds to them (D-GM-152).

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| domain | text | no | primary key | |

## takeout_folder_set

A set of folders a message is in, and how many messages are in exactly that set (GM-07). The Move step sums them per folder; nothing queries one folder in SQL.

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| id | integer | no | primary key | |
| folder_names | text | no | unique, json array check | The folder names, sorted |
| message_count | integer | no | check >= 0 | |

## takeout_calendar

A calendar file in the archive, and its event count (GM-09).

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| name | text | no | primary key | The file's name |
| event_count | integer | no | check >= 0 | |

## takeout_filter

A Gmail filter from the archive, as two plain lines (GM-12). Shown in id order, the file's order.

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| id | integer | no | primary key | Assigned by the database, in the file's order (MOD-258) |
| criteria | text | no | | What it matches, such as `From alerts@…` |
| action | text | no | | What it does, such as `Skip the Inbox, label News` |
| is_forwarding | integer | no | default 0 | It forwards mail somewhere |

## contact

A contact card from the archive (GM-19). Shown in id order, the file's order.

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| id | integer | no | primary key | Assigned by the database, in the file's order (MOD-258) |
| name | text | no | | The card's name; '' when it has none |

## contact_email

An address on a contact card, up to 100 a card. A child table, since Tell matches an address against the cards (D-APP-085).

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| id | integer | no | primary key | Keeps the card's order |
| contact_id | integer | no | foreign key to contact, on delete cascade | |
| email | text | no | check (email <> '') | As on the card |

Index `index_contact_email_on_contact_id` (contact_id, id), and `index_contact_email_on_email` on (email collate nocase), for the match.

## Single rows

Each table holds one row, `id integer primary key`, named check `check_<table>_one_row` (id = 1).

| Table | What its one row says | Fields, each with its type, null, and default |
| --- | --- | --- |
| takeout_mail_export | The export the read mail came from (D-GM-151). No row: no mail read | export_name text, not null, check (export_name <> ''), such as `takeout-<stamp>` |
| takeout_progress | The messages read before a pause. No row: no read paused | message_count integer, not null, check >= 0 |
| takeout_summary | The read's totals, from the archive or from Gmail over IMAP. Its presence marks the read finished | message_count integer, not null, check >= 0<br>• mailbox_bytes integer, not null, check >= 0<br>• contact_count integer, not null, check >= 0<br>• calendar_count integer, not null, check >= 0<br>• service_estimate_count integer, not null, check >= 0: distinct sender domains, the GM-02 estimate<br>• is_mail_missing, is_contacts_missing, is_calendars_missing integer, not null, default 0: what the source lacked |
| takeout_filter_file | Whether the archive held a filter file (GM-12). No row: no archive read | has_filter_file integer, not null, default 0 |
| takeout_owner | The user's own Gmail address (GM-19): the most common Delivered-To, then To, or the Gmail login, lower case. No row: not known | address text, not null, check (address <> '') |
| extra_archive | An archive was read beside Gmail over IMAP, for its contacts, calendars, and filters. The row's presence is the whole fact | id only |
