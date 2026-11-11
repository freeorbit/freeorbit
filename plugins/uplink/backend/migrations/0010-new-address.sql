CREATE TABLE new_address (
        id INTEGER PRIMARY KEY CHECK (id = 1),
        address TEXT NOT NULL,
        provider_id TEXT NOT NULL
    );