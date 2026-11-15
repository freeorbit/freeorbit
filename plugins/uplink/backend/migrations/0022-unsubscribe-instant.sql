ALTER TABLE found_service ADD COLUMN unsubscribe_at INTEGER;
ALTER TABLE found_service ADD COLUMN unsubscribe_off_site INTEGER NOT NULL DEFAULT 0;
