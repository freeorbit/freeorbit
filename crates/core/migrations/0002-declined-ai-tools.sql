CREATE TABLE declined_ai_tool (
        plugin_id TEXT NOT NULL REFERENCES plugin_state(id),
        tool_id TEXT NOT NULL,
        PRIMARY KEY (plugin_id, tool_id)
    );