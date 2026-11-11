CREATE TABLE watch_proposal (
        organization TEXT PRIMARY KEY,
        name TEXT NOT NULL,
        count INTEGER NOT NULL,
        earliest TEXT,
        latest TEXT,
        kinds TEXT NOT NULL,
        domains TEXT NOT NULL,
        addresses TEXT NOT NULL,
        state TEXT NOT NULL
    );
    CREATE TABLE watch_state (
        id INTEGER PRIMARY KEY CHECK (id = 1),
        stopped INTEGER NOT NULL,
        checked TEXT,
        forwarded INTEGER NOT NULL,
        problem TEXT,
        archive_read TEXT
    );
    CREATE TABLE finish_backup (
        id INTEGER PRIMARY KEY CHECK (id = 1),
        state TEXT NOT NULL,
        day TEXT NOT NULL
    );
    CREATE TABLE finish_retire (
        id INTEGER PRIMARY KEY CHECK (id = 1),
        choice TEXT NOT NULL,
        day TEXT NOT NULL
    );