CREATE TABLE save_target (
        plugin_id TEXT NOT NULL,
        key TEXT NOT NULL,
        path TEXT NOT NULL,
        folder INTEGER NOT NULL,
        PRIMARY KEY (plugin_id, key)
    );