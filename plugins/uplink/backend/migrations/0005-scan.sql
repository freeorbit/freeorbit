CREATE TABLE scan_progress (
        id INTEGER PRIMARY KEY CHECK (id = 1),
        messages INTEGER NOT NULL,
        finished INTEGER NOT NULL
    );
    CREATE TABLE found_service (
        organization TEXT PRIMARY KEY,
        name TEXT NOT NULL,
        name_rank INTEGER NOT NULL,
        count INTEGER NOT NULL,
        earliest TEXT,
        latest TEXT,
        kinds TEXT NOT NULL
    );