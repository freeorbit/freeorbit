CREATE TABLE request_event (
        id INTEGER PRIMARY KEY,
        request_id INTEGER NOT NULL REFERENCES request (id) ON DELETE CASCADE,
        kind TEXT NOT NULL,
        on_date TEXT NOT NULL,
        note TEXT NOT NULL DEFAULT '',
        value TEXT
    );
    CREATE INDEX request_event_request ON request_event (request_id);
    ALTER TABLE request ADD COLUMN received_on TEXT;