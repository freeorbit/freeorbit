-- Chunk CH-57: which built-in look draws the app (APP-39, D-DS-164).
-- Freeorbit is a new install's look; 0004 keeps an existing install on Breeze.
-- look_scheme stays Breeze's own choice of scheme, kept while Freeorbit is on.
-- look_corners 'breeze' is the look's own corners, whichever look is on.
-- Undo: ALTER TABLE app_setting DROP COLUMN look_name;

ALTER TABLE app_setting ADD COLUMN look_name TEXT NOT NULL DEFAULT 'freeorbit'
    CHECK (look_name IN ('freeorbit', 'breeze'));
