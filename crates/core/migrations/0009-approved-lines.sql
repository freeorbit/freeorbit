CREATE TABLE approved_line (
        plugin_id TEXT NOT NULL,
        line TEXT NOT NULL,
        PRIMARY KEY (plugin_id, line)
    );
    ALTER TABLE plugin_state ADD COLUMN lines_recorded INTEGER NOT NULL DEFAULT 0;