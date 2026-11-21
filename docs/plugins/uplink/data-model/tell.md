# Uplink data model: Tell

Who the user picked to tell about the new address, the message, and each person's result (GM-19, GM-20, GM-30). Part of [Uplink's data model](../data-model.md). Its SQL is in `plugins/uplink/backend/src/tell/store.rs`.

The tables stand alone. A pick or a result names a person by address, lower case, not by a contact row: a result stays after the archive, and its contacts, are forgotten.

## tell_pick

An address the user picked to tell. Forgetting the archive clears the picks.

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| email | text | no | primary key, check (email = lower(email) and email <> '') | |

## tell_result

One person's result: sent, failed, or told by hand.

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| email | text | no | primary key, check (email = lower(email) and email <> '') | |
| name | text | no | default '' | The name sent to; '' when told by hand |
| state | text | no | check in ('sent', 'failed', 'told') | |
| failure | text | no | default '' | Why it failed. Check `check_tell_result_failure`: '' unless failed |

## Single rows

Each table holds one row, `id integer primary key`, named check `check_<table>_one_row` (id = 1).

| Table | What its one row says | Fields, each with its type, null, and default |
| --- | --- | --- |
| tell_message | The subject and body, once the user edits. No row: the template | subject text, not null<br>• body text, not null<br>• is_drafted integer, not null, default 0: the assistant drafted the body (GM-30)<br>• updated_at text, not null, instant check |
| tell_done | The user finished Tell. No row: not finished | is_nobody_told integer, not null, default 0: finished without telling anyone (GM-19) |
