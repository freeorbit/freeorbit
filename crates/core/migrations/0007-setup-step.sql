-- Chunk CH-69: where the first-run setup is (APP-46, D-APP-145). Null on a
-- fresh install, so the setup opens after the privacy promise; Next saves the
-- step reached, and Finish or Skip setup saves 'done'. An install that had
-- already passed the privacy promise is marked done here, so an update never
-- shows the setup; a restore marks it done too.
-- Undo: ALTER TABLE app_state DROP COLUMN setup_step;

ALTER TABLE app_state ADD COLUMN setup_step TEXT
    CHECK (setup_step IN ('look', 'comfort', 'updates', 'assistant', 'done'));

UPDATE app_state SET setup_step = 'done'
    WHERE (SELECT is_privacy_accepted FROM app_setting WHERE id = 1) = 1;
