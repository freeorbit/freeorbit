# Uplink data model: Finish

The mailbox watch's state, the final backup, and Gmail's retirement (GM-21 to GM-23). The watch's proposals are `service` rows with a proposal state, in the [Checklist](checklist.md) part (D-GM-171). Part of [Uplink's data model](../data-model.md). Its SQL is in `plugins/uplink/backend/src/finish/store.rs`.

## Single rows

Each table holds one row, `id integer primary key`, named check `check_<table>_one_row` (id = 1).

| Table | What its one row says | Fields, each with its type, null, and default |
| --- | --- | --- |
| watch_state | The watch's last check, and where its Inbox read got to (D-GM-140) | is_stopped integer, not null, default 0<br>• checked_at text, null, instant check: the last check, shown in local time<br>• forwarded_count integer, not null, default 0, check >= 0: forwarded messages counted<br>• problem text, null, check in ('refused', 'unreachable'): from the last check<br>• archive_read_on text, null, day check: when a newer Takeout was read<br>• inbox_uid_validity integer, null: the Inbox's UIDVALIDITY at the last read<br>• inbox_last_uid integer, null: the last UID read, for the next check to read past<br>• Check `check_watch_state_inbox`: the two inbox fields are both set or both null |
| finish_backup | The final backup done or skipped (GM-22). No row: not started | state text, not null, check in ('done', 'skipped')<br>• set_on text, not null, day check |
| finish_retire | Gmail kept dormant or deleted (GM-23). Setting it finishes the journey | choice text, not null, check in ('dormant', 'deleted')<br>• set_on text, not null, day check |
