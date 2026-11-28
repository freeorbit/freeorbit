-- Chunk CH-57: the settings row an existing install already has keeps Breeze,
-- the only look it had, so nobody's app changes under them (D-DS-164). A new
-- install's row is made after the migrations, so it keeps 0003's default.
-- Kept apart from 0003, since a schema change is not mixed with a fill
-- (DATA-MIGRATE, DATA-006).
-- Undo: nothing to undo apart from 0003; the value is the column's own.

UPDATE app_setting SET look_name = 'breeze';
