CREATE TABLE gmail_imap_account (
        id INTEGER PRIMARY KEY CHECK (id = 1),
        user TEXT NOT NULL
    );
    CREATE TABLE gmail_imap_folder (
        n INTEGER PRIMARY KEY,
        name TEXT NOT NULL,
        count INTEGER NOT NULL
    );
    CREATE TABLE gmail_imap_message (
        id TEXT PRIMARY KEY,
        labels TEXT NOT NULL
    );
    CREATE TABLE archive_extras (
        id INTEGER PRIMARY KEY CHECK (id = 1)
    );