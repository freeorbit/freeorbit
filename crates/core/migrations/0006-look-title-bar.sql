-- Chunk CH-61: the title bar (APP-39.14, D-DS-173). 'own' is the app's own,
-- drawn by the look; 'system' is the system's frame, from the next launch.
-- Reset to defaults puts 'own' back.
-- Undo: ALTER TABLE app_setting DROP COLUMN look_title_bar;

ALTER TABLE app_setting ADD COLUMN look_title_bar TEXT NOT NULL DEFAULT 'own'
    CHECK (look_title_bar IN ('own', 'system'));
