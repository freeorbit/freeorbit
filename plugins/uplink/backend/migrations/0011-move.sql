CREATE TABLE takeout_folder_set (
        folders TEXT PRIMARY KEY,
        messages INTEGER NOT NULL
    );
    CREATE TABLE takeout_calendar (
        name TEXT PRIMARY KEY,
        events INTEGER NOT NULL
    );
    CREATE TABLE move_choice (
        kind TEXT NOT NULL,
        name TEXT NOT NULL,
        included INTEGER NOT NULL,
        PRIMARY KEY (kind, name)
    );
    CREATE TABLE move_item (
        item TEXT PRIMARY KEY,
        state TEXT NOT NULL,
        saved INTEGER NOT NULL
    );
    CREATE TABLE move_mail_progress (
        id INTEGER PRIMARY KEY CHECK (id = 1),
        seen INTEGER NOT NULL,
        written INTEGER NOT NULL,
        bytes INTEGER NOT NULL
    );
    CREATE TABLE move_check (
        item TEXT PRIMARY KEY,
        typed INTEGER,
        accepted INTEGER NOT NULL
    );