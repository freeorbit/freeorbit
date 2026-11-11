CREATE TABLE plugin_secret (
        plugin_id TEXT NOT NULL,
        key TEXT NOT NULL,
        PRIMARY KEY (plugin_id, key)
    );