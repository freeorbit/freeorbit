CREATE TABLE provider_choice (
        id INTEGER PRIMARY KEY CHECK (id = 1),
        privacy TEXT NOT NULL,
        price TEXT NOT NULL,
        domain TEXT NOT NULL,
        encryption TEXT NOT NULL,
        storage TEXT NOT NULL,
        provider_id TEXT
    );