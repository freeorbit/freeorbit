CREATE TABLE takeout_owner (
        id INTEGER PRIMARY KEY CHECK (id = 1),
        address TEXT NOT NULL
    );
    CREATE TABLE contact (
        n INTEGER PRIMARY KEY,
        name TEXT NOT NULL,
        emails TEXT NOT NULL
    );
    CREATE TABLE tell_pick (
        email TEXT PRIMARY KEY
    );
    CREATE TABLE tell_message (
        id INTEGER PRIMARY KEY CHECK (id = 1),
        subject TEXT NOT NULL,
        body TEXT NOT NULL
    );
    CREATE TABLE tell_result (
        email TEXT PRIMARY KEY,
        name TEXT NOT NULL,
        state TEXT NOT NULL,
        message TEXT NOT NULL
    );
    CREATE TABLE tell_done (
        id INTEGER PRIMARY KEY CHECK (id = 1),
        nobody INTEGER NOT NULL
    );