# Uplink data model: Gmail over IMAP

The Gmail login, its folders, and each message's labels, while Gmail over IMAP is where mail comes from (GM-26). The scan and the copy read the messages from here. Part of [Uplink's data model](../data-model.md). Its SQL is in `plugins/uplink/backend/src/gmail_imap/store.rs`.

The tables stand alone: a read replaces the folders and messages whole, and the copy names a Gmail folder by its name (see [Move](move.md)).

## gmail_imap_folder

A Gmail folder and its message count, in the server's order.

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| id | integer | no | primary key | The server's order |
| name | text | no | unique, check (name <> '') | The folder's name on the server |
| message_count | integer | no | check >= 0 | From the last count |

## gmail_imap_message

A distinct Gmail message and its labels, for the scan and the copy. Up to 250,000 rows.

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| message_id | text | no | primary key | The Message-ID, or `<no-id:folder:uid>` when it has none |
| labels | text | no | json array check | Its labels as Gmail names them, with `Unread`. JSON, not a child table, for size (Exceptions, D-GM-171) |

Written whole when a read finishes; the scan and the copy read it.

## gmail_imap_read

A message a read under way has read so far. Each page lands here with `gmail_imap_progress` in one commit, so a pause costs one page and the next read goes on from them; a finished read moves them into `gmail_imap_message` and empties this table (PERF-038, PERF-055, ERR-083, migration 0002).

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| message_id | text | no | primary key | As in gmail_imap_message |
| labels | text | no | json array check | Its labels so far, without `Unread` |
| is_read | integer | no | default 0, check in (0, 1) | Read in some folder so far |
| size_bytes | integer | no | default 0, check >= 0 | Its largest stated size, for the summary |
| from_domain | text | yes | | The From address's domain, for the service estimate. Null: none read |

## Single rows

| Table | What its one row says | Fields, each with its type, null, and default |
| --- | --- | --- |
| gmail_imap_account | The Gmail login. Present means mail comes from Gmail. `id integer primary key`, check `check_gmail_imap_account_one_row` (id = 1) | username text, not null, check (username <> '') |
| gmail_imap_progress | Where a read under way got to: folders before it, in the server's order, are read whole (PERF-038). No row: no read under way. A sign-in empties it (ERR-083) | folder_name text, not null, check (folder_name <> '')<br>• uid_validity integer, not null, check >= 0<br>• last_uid integer, not null, check >= 0<br>• next_number integer, not null, check >= 1: the next message to read (PERF-058)<br>• message_count, folder_message_count integer, not null, check >= 0<br>• Check `check_gmail_imap_progress_counts`: the folder's count within the whole |
