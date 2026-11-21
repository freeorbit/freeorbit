# Uplink data model: Gmail over IMAP

The Gmail login, its folders, and each message's labels, while Gmail over IMAP is where mail comes from (GM-26). The scan and the copy read the messages from here. Part of [Uplink's data model](../data-model.md). Its SQL is in `plugins/uplink/backend/src/gmail_imap/store.rs`.

The three tables stand alone: a read replaces the folders and messages whole, and the copy names a Gmail folder by its name (see [Move](move.md)).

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

## Single rows

| Table | What its one row says | Fields, each with its type, null, and default |
| --- | --- | --- |
| gmail_imap_account | The Gmail login. Present means mail comes from Gmail. `id integer primary key`, check `check_gmail_imap_account_one_row` (id = 1) | username text, not null, check (username <> '') |
