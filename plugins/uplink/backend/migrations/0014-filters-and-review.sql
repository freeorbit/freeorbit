CREATE TABLE takeout_filter_file (
        id INTEGER PRIMARY KEY CHECK (id = 1),
        present INTEGER NOT NULL
    );
    CREATE TABLE takeout_filter (
        n INTEGER PRIMARY KEY,
        criteria TEXT NOT NULL,
        action TEXT NOT NULL,
        forwards INTEGER NOT NULL
    );
    CREATE TABLE review_mark (
        kind TEXT NOT NULL,
        key TEXT NOT NULL,
        mark TEXT NOT NULL,
        PRIMARY KEY (kind, key)
    );
    CREATE TABLE forward_state (
        id INTEGER PRIMARY KEY CHECK (id = 1),
        added INTEGER NOT NULL,
        confirmed INTEGER NOT NULL,
        turned_on INTEGER NOT NULL,
        keep_copy INTEGER NOT NULL
    );