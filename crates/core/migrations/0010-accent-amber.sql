-- Chunk CH-83: a new install's accent is Amber (D-DS-203, D-DS-209). SQLite
-- cannot change a column's default, so app_setting is rebuilt with every
-- column as it was and accent's default 'amber', and its row copied as it
-- is: an existing install keeps the accent it has. One change with its copy
-- (DATA-MIGRATE).
-- Undo: the same rebuild with accent's default 'blue'.

CREATE TABLE app_setting_new (
    id INTEGER PRIMARY KEY CONSTRAINT check_app_setting_one_row CHECK (id = 1),
    is_privacy_accepted INTEGER NOT NULL DEFAULT 0 CHECK (is_privacy_accepted IN (0, 1)),
    is_assistant_on INTEGER NOT NULL DEFAULT 0 CHECK (is_assistant_on IN (0, 1)),
    appearance TEXT NOT NULL DEFAULT 'dark' CHECK (appearance IN ('light', 'dark')),
    accent TEXT NOT NULL DEFAULT 'amber' CHECK (accent IN ('sage', 'blue', 'violet', 'amber')),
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
    launch_when_paused TEXT NOT NULL DEFAULT 'ask'
        CHECK (launch_when_paused IN ('ask', 'resume', 'catalog')),
    look_name TEXT NOT NULL DEFAULT 'freeorbit' CHECK (look_name IN ('freeorbit', 'breeze')),
    look_motion TEXT NOT NULL DEFAULT 'system' CHECK (look_motion IN ('system', 'reduce', 'full')),
    look_title_bar TEXT NOT NULL DEFAULT 'own' CHECK (look_title_bar IN ('own', 'system')),
    is_support_notice_on INTEGER NOT NULL DEFAULT 1 CHECK (is_support_notice_on IN (0, 1)),
    is_support_given INTEGER NOT NULL DEFAULT 0 CHECK (is_support_given IN (0, 1)),
    CONSTRAINT check_app_setting_cloud_pair CHECK ((cloud_address IS NULL) = (cloud_model IS NULL))
) STRICT;

INSERT INTO app_setting_new (
    id, is_privacy_accepted, is_assistant_on, appearance, accent, look_scheme, look_density,
    look_font, look_text_size, look_corners, is_update_check_on, ollama_address, default_model,
    cloud_address, cloud_model, is_claude_confirmed, updated_at, launch_when_paused, look_name,
    look_motion, look_title_bar, is_support_notice_on, is_support_given
)
SELECT
    id, is_privacy_accepted, is_assistant_on, appearance, accent, look_scheme, look_density,
    look_font, look_text_size, look_corners, is_update_check_on, ollama_address, default_model,
    cloud_address, cloud_model, is_claude_confirmed, updated_at, launch_when_paused, look_name,
    look_motion, look_title_bar, is_support_notice_on, is_support_given
FROM app_setting;

DROP TABLE app_setting;
ALTER TABLE app_setting_new RENAME TO app_setting;

CREATE TRIGGER trigger_app_setting_updated_at AFTER UPDATE ON app_setting
    WHEN new.updated_at IS old.updated_at
BEGIN
    UPDATE app_setting SET updated_at = strftime('%Y-%m-%dT%H:%M:%SZ', 'now') WHERE id = new.id;
END;
