ALTER TABLE request ADD COLUMN sent_on TEXT;
    ALTER TABLE request ADD COLUMN edited INTEGER NOT NULL DEFAULT 0;
    CREATE TABLE company_detail (
        company_id INTEGER PRIMARY KEY REFERENCES company (id) ON DELETE CASCADE,
        name TEXT NOT NULL DEFAULT '',
        account TEXT NOT NULL DEFAULT '',
        updated TEXT NOT NULL
    );