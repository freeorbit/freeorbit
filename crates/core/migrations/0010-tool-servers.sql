CREATE TABLE tool_server (address TEXT PRIMARY KEY);
    INSERT OR IGNORE INTO tool_server (address)
        SELECT value FROM settings WHERE key = 'tool_address';
    DELETE FROM settings WHERE key IN ('tool_address', 'tool_name', 'tool_text');
    CREATE TABLE plugin_tool_use (
        plugin_id TEXT NOT NULL,
        use_id TEXT NOT NULL,
        permission TEXT NOT NULL,
        server TEXT,
        tool TEXT,
        PRIMARY KEY (plugin_id, use_id)
    );