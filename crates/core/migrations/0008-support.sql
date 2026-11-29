-- Chunk CH-52: the yearly support card (APP-47, D-APP-148). Decided on this
-- computer from two choices and three instants: the card is due when it is on,
-- not given, 30 days after the first run, once a job has finished, and a year
-- after the last Not now. The fill for installs from before this is 0009,
-- since a schema change is not mixed with a fill (DATA-MIGRATE, DATA-007).
-- Undo: ALTER TABLE app_setting DROP COLUMN is_support_notice_on;
--       ALTER TABLE app_setting DROP COLUMN is_support_given;
--       ALTER TABLE app_state DROP COLUMN first_run_at;
--       ALTER TABLE app_state DROP COLUMN first_job_done_at;
--       ALTER TABLE app_state DROP COLUMN support_not_now_at;

ALTER TABLE app_setting ADD COLUMN is_support_notice_on INTEGER NOT NULL DEFAULT 1
    CHECK (is_support_notice_on IN (0, 1));
ALTER TABLE app_setting ADD COLUMN is_support_given INTEGER NOT NULL DEFAULT 0
    CHECK (is_support_given IN (0, 1));
ALTER TABLE app_state ADD COLUMN first_run_at TEXT
    CHECK (first_run_at LIKE '____-__-__T__:__:__Z');
ALTER TABLE app_state ADD COLUMN first_job_done_at TEXT
    CHECK (first_job_done_at LIKE '____-__-__T__:__:__Z');
ALTER TABLE app_state ADD COLUMN support_not_now_at TEXT
    CHECK (support_not_now_at LIKE '____-__-__T__:__:__Z');
