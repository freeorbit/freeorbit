CREATE TABLE approved_host (
        plugin_id TEXT NOT NULL,
        host_id TEXT NOT NULL,
        host TEXT NOT NULL,
        port INTEGER NOT NULL,
        PRIMARY KEY (plugin_id, host_id)
    );