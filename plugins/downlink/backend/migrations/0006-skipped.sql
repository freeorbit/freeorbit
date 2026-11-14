CREATE TABLE skipped (
        id INTEGER PRIMARY KEY,
        kind TEXT NOT NULL CHECK (kind IN ('domain', 'name')),
        value TEXT NOT NULL,
        UNIQUE (kind, value)
    );
ALTER TABLE request ADD COLUMN sent_to TEXT;
ALTER TABLE request ADD COLUMN id_reply_draft TEXT;
ALTER TABLE request ADD COLUMN complaint_draft TEXT;
CREATE TABLE test_company_list (
        id INTEGER PRIMARY KEY CHECK (id = 1),
        toml TEXT NOT NULL
    );
