-- Chunk 38t: core's schema, from docs/app/data-model.md (D-APP-084).
-- Every instant is ISO 8601 UTC text to the second (SQLITE-TIME).

-- Settings

CREATE TABLE app_setting (
    id INTEGER PRIMARY KEY CONSTRAINT check_app_setting_one_row CHECK (id = 1),
    is_privacy_accepted INTEGER NOT NULL DEFAULT 0 CHECK (is_privacy_accepted IN (0, 1)),
    is_assistant_on INTEGER NOT NULL DEFAULT 0 CHECK (is_assistant_on IN (0, 1)),
    appearance TEXT NOT NULL DEFAULT 'dark' CHECK (appearance IN ('light', 'dark')),
    accent TEXT NOT NULL DEFAULT 'blue' CHECK (accent IN ('sage', 'blue', 'violet', 'amber')),
    look_scheme TEXT NOT NULL DEFAULT 'breeze' CHECK (look_scheme IN ('breeze', 'sage')),
    look_density TEXT NOT NULL DEFAULT 'comfortable'
        CHECK (look_density IN ('comfortable', 'compact')),
    look_font TEXT NOT NULL DEFAULT 'noto' CHECK (look_font IN ('noto', 'system')),
    look_text_size TEXT NOT NULL DEFAULT 'normal'
        CHECK (look_text_size IN ('normal', 'small', 'large')),
    look_corners TEXT NOT NULL DEFAULT 'breeze'
        CHECK (look_corners IN ('breeze', 'square', 'round')),
    is_update_check_on INTEGER NOT NULL DEFAULT 0 CHECK (is_update_check_on IN (0, 1)),
    ollama_address TEXT NOT NULL DEFAULT 'http://127.0.0.1:11434',
    default_model TEXT,
    cloud_address TEXT,
    cloud_model TEXT,
    is_claude_confirmed INTEGER NOT NULL DEFAULT 0 CHECK (is_claude_confirmed IN (0, 1)),
    updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))
        CHECK (updated_at LIKE '____-__-__T__:__:__Z'),
    CONSTRAINT check_app_setting_cloud_pair CHECK ((cloud_address IS NULL) = (cloud_model IS NULL))
) STRICT;

CREATE TABLE app_state (
    id INTEGER PRIMARY KEY CONSTRAINT check_app_state_one_row CHECK (id = 1),
    last_backup_at TEXT CHECK (last_backup_at LIKE '____-__-__T__:__:__Z'),
    restored_backup_made_at TEXT CHECK (restored_backup_made_at LIKE '____-__-__T__:__:__Z'),
    last_update_check_at TEXT CHECK (last_update_check_at LIKE '____-__-__T__:__:__Z'),
    downloading_model_id TEXT
) STRICT;

CREATE TABLE local_model_ready (
    model_id TEXT NOT NULL PRIMARY KEY,
    ready_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))
        CHECK (ready_at LIKE '____-__-__T__:__:__Z')
) STRICT;

CREATE TABLE cloud_address_confirmed (
    address TEXT NOT NULL PRIMARY KEY,
    confirmed_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))
        CHECK (confirmed_at LIKE '____-__-__T__:__:__Z')
) STRICT;

CREATE TABLE claude_spend (
    month TEXT NOT NULL PRIMARY KEY CHECK (month LIKE '____-__'),
    spent_usd_micros INTEGER NOT NULL DEFAULT 0 CHECK (spent_usd_micros >= 0),
    estimated_usd_micros INTEGER NOT NULL DEFAULT 0 CHECK (estimated_usd_micros >= 0)
) STRICT;

-- Plugins

CREATE TABLE plugin (
    id TEXT NOT NULL PRIMARY KEY,
    is_installed INTEGER NOT NULL DEFAULT 0 CHECK (is_installed IN (0, 1)),
    is_enabled INTEGER NOT NULL DEFAULT 0 CHECK (is_enabled IN (0, 1)),
    approved_version TEXT,
    assistant_model TEXT,
    is_model_tip_dismissed INTEGER NOT NULL DEFAULT 0 CHECK (is_model_tip_dismissed IN (0, 1)),
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))
        CHECK (created_at LIKE '____-__-__T__:__:__Z'),
    updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))
        CHECK (updated_at LIKE '____-__-__T__:__:__Z'),
    CONSTRAINT check_plugin_enabled_when_installed CHECK (NOT (is_enabled = 1 AND is_installed = 0))
) STRICT;

CREATE TABLE plugin_approved_line (
    plugin_id TEXT NOT NULL
        CONSTRAINT fk_plugin_approved_line_plugin_id REFERENCES plugin (id) ON DELETE CASCADE,
    line TEXT NOT NULL,
    PRIMARY KEY (plugin_id, line)
) STRICT;

CREATE TABLE plugin_declined_ai_tool (
    plugin_id TEXT NOT NULL
        CONSTRAINT fk_plugin_declined_ai_tool_plugin_id REFERENCES plugin (id) ON DELETE CASCADE,
    tool_id TEXT NOT NULL,
    PRIMARY KEY (plugin_id, tool_id)
) STRICT;

CREATE TABLE keychain_entry (
    id INTEGER PRIMARY KEY,
    plugin_id TEXT
        CONSTRAINT fk_keychain_entry_plugin_id REFERENCES plugin (id) ON DELETE CASCADE,
    secret_name TEXT NOT NULL
) STRICT;

CREATE UNIQUE INDEX unique_keychain_entry_owner_name
    ON keychain_entry (ifnull(plugin_id, ''), secret_name);

CREATE INDEX index_keychain_entry_on_plugin_id ON keychain_entry (plugin_id);

CREATE TABLE plugin_tool_use (
    plugin_id TEXT NOT NULL
        CONSTRAINT fk_plugin_tool_use_plugin_id REFERENCES plugin (id) ON DELETE CASCADE,
    use_id TEXT NOT NULL,
    permission TEXT NOT NULL DEFAULT 'ask' CHECK (permission IN ('ask', 'allow', 'off')),
    PRIMARY KEY (plugin_id, use_id)
) STRICT;

CREATE TABLE tool_server (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    address TEXT NOT NULL CONSTRAINT unique_tool_server_address UNIQUE,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))
        CHECK (created_at LIKE '____-__-__T__:__:__Z')
) STRICT;

CREATE TABLE plugin_tool_choice (
    plugin_id TEXT NOT NULL,
    use_id TEXT NOT NULL,
    tool_server_id INTEGER NOT NULL
        CONSTRAINT fk_plugin_tool_choice_tool_server_id REFERENCES tool_server (id) ON DELETE CASCADE,
    tool TEXT NOT NULL,
    PRIMARY KEY (plugin_id, use_id),
    CONSTRAINT fk_plugin_tool_choice_use FOREIGN KEY (plugin_id, use_id)
        REFERENCES plugin_tool_use (plugin_id, use_id) ON DELETE CASCADE
) STRICT;

CREATE INDEX index_plugin_tool_choice_on_tool_server_id ON plugin_tool_choice (tool_server_id);

-- Journeys

CREATE TABLE journey_place (
    plugin_id TEXT NOT NULL PRIMARY KEY
        CONSTRAINT fk_journey_place_plugin_id REFERENCES plugin (id) ON DELETE CASCADE,
    part TEXT NOT NULL DEFAULT '',
    item TEXT NOT NULL DEFAULT '',
    use_order INTEGER NOT NULL CONSTRAINT unique_journey_place_use_order UNIQUE
) STRICT;

CREATE TABLE hidden_help (
    plugin_id TEXT NOT NULL
        CONSTRAINT fk_hidden_help_plugin_id REFERENCES plugin (id) ON DELETE CASCADE,
    step_id TEXT NOT NULL,
    PRIMARY KEY (plugin_id, step_id)
) STRICT;

-- Files and hosts

CREATE TABLE approved_file (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    plugin_id TEXT NOT NULL
        CONSTRAINT fk_approved_file_plugin_id REFERENCES plugin (id) ON DELETE CASCADE,
    file_key TEXT NOT NULL,
    path TEXT NOT NULL,
    name TEXT NOT NULL,
    size_bytes INTEGER NOT NULL CHECK (size_bytes >= 0),
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))
        CHECK (created_at LIKE '____-__-__T__:__:__Z'),
    updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))
        CHECK (updated_at LIKE '____-__-__T__:__:__Z')
) STRICT;

CREATE INDEX index_approved_file_on_plugin_id_file_key_id ON approved_file (plugin_id, file_key, id);

CREATE TABLE save_target (
    plugin_id TEXT NOT NULL
        CONSTRAINT fk_save_target_plugin_id REFERENCES plugin (id) ON DELETE CASCADE,
    target_key TEXT NOT NULL,
    path TEXT NOT NULL,
    is_folder INTEGER NOT NULL CHECK (is_folder IN (0, 1)),
    updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))
        CHECK (updated_at LIKE '____-__-__T__:__:__Z'),
    PRIMARY KEY (plugin_id, target_key)
) STRICT;

CREATE TABLE approved_host (
    plugin_id TEXT NOT NULL
        CONSTRAINT fk_approved_host_plugin_id REFERENCES plugin (id) ON DELETE CASCADE,
    host_id TEXT NOT NULL,
    host TEXT NOT NULL,
    port INTEGER NOT NULL CHECK (port BETWEEN 1 AND 65535),
    updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))
        CHECK (updated_at LIKE '____-__-__T__:__:__Z'),
    PRIMARY KEY (plugin_id, host_id)
) STRICT;

-- Jobs

CREATE TABLE job (
    id INTEGER PRIMARY KEY,
    plugin_id TEXT CONSTRAINT fk_job_plugin_id REFERENCES plugin (id) ON DELETE CASCADE,
    kind TEXT NOT NULL,
    state TEXT NOT NULL CHECK (state IN ('running', 'paused', 'failed', 'done')),
    title TEXT NOT NULL,
    part TEXT NOT NULL DEFAULT '',
    done_count INTEGER NOT NULL DEFAULT 0 CHECK (done_count >= 0),
    total_count INTEGER NOT NULL DEFAULT 0 CHECK (total_count >= 0),
    message TEXT NOT NULL DEFAULT '',
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))
        CHECK (created_at LIKE '____-__-__T__:__:__Z')
) STRICT;

CREATE UNIQUE INDEX unique_job_owner_kind ON job (ifnull(plugin_id, ''), kind);

CREATE INDEX index_job_on_plugin_id ON job (plugin_id);

-- updated_at on each change

CREATE TRIGGER trigger_app_setting_updated_at AFTER UPDATE ON app_setting
    WHEN new.updated_at IS old.updated_at
BEGIN
    UPDATE app_setting SET updated_at = strftime('%Y-%m-%dT%H:%M:%SZ', 'now') WHERE id = new.id;
END;

CREATE TRIGGER trigger_plugin_updated_at AFTER UPDATE ON plugin
    WHEN new.updated_at IS old.updated_at
BEGIN
    UPDATE plugin SET updated_at = strftime('%Y-%m-%dT%H:%M:%SZ', 'now') WHERE id = new.id;
END;

CREATE TRIGGER trigger_approved_file_updated_at AFTER UPDATE ON approved_file
    WHEN new.updated_at IS old.updated_at
BEGIN
    UPDATE approved_file SET updated_at = strftime('%Y-%m-%dT%H:%M:%SZ', 'now') WHERE id = new.id;
END;

CREATE TRIGGER trigger_save_target_updated_at AFTER UPDATE ON save_target
    WHEN new.updated_at IS old.updated_at
BEGIN
    UPDATE save_target SET updated_at = strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
        WHERE plugin_id = new.plugin_id AND target_key = new.target_key;
END;

CREATE TRIGGER trigger_approved_host_updated_at AFTER UPDATE ON approved_host
    WHEN new.updated_at IS old.updated_at
BEGIN
    UPDATE approved_host SET updated_at = strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
        WHERE plugin_id = new.plugin_id AND host_id = new.host_id;
END;
