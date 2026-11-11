CREATE TABLE hidden_help (
        plugin_id TEXT NOT NULL,
        step_id TEXT NOT NULL,
        PRIMARY KEY (plugin_id, step_id)
    );