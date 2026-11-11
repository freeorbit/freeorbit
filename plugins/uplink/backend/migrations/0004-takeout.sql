CREATE TABLE takeout_progress (
        id INTEGER PRIMARY KEY CHECK (id = 1),
        messages INTEGER NOT NULL
    );
    CREATE TABLE takeout_domain (
        domain TEXT PRIMARY KEY
    );
    CREATE TABLE takeout_summary (
        id INTEGER PRIMARY KEY CHECK (id = 1),
        messages INTEGER NOT NULL,
        mailbox_bytes INTEGER NOT NULL,
        contacts INTEGER NOT NULL,
        calendars INTEGER NOT NULL,
        service_estimate INTEGER NOT NULL,
        missing TEXT NOT NULL
    );