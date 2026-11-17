-- The mailbox watch reads only Inbox mail newer than its last check (D-GM-140).
ALTER TABLE watch_state ADD COLUMN inbox_validity INTEGER;
ALTER TABLE watch_state ADD COLUMN inbox_last_uid INTEGER;
