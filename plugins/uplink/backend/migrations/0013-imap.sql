CREATE TABLE imap_account (
        id INTEGER PRIMARY KEY CHECK (id = 1),
        user TEXT NOT NULL
    );
    CREATE TABLE imap_folder (
        gmail TEXT PRIMARY KEY,
        dest TEXT NOT NULL,
        new_folder INTEGER NOT NULL,
        state TEXT NOT NULL,
        copied INTEGER NOT NULL,
        turned_away INTEGER NOT NULL,
        message TEXT NOT NULL,
        counted INTEGER,
        accepted INTEGER NOT NULL
    );
    CREATE TABLE imap_progress (
        id INTEGER PRIMARY KEY CHECK (id = 1),
        seen INTEGER NOT NULL
    );