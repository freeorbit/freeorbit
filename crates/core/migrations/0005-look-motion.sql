-- Chunk CH-58: Reduce motion (APP-26.14, D-APP-129). 'system' follows the
-- system's own setting until the user turns the switch on ('reduce') or off
-- ('full'); Reset to defaults puts 'system' back.
-- Undo: ALTER TABLE app_setting DROP COLUMN look_motion;

ALTER TABLE app_setting ADD COLUMN look_motion TEXT NOT NULL DEFAULT 'system'
    CHECK (look_motion IN ('system', 'reduce', 'full'));
