ALTER TABLE imap_account ADD COLUMN provider_id TEXT;
    UPDATE imap_account SET provider_id = (SELECT provider_id FROM provider_pick WHERE id = 1);
