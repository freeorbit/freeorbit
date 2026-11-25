-- Chunk 39f: what launch does with a paused move (APP-11.6, D-APP-092).
-- Ask me is the default, so an existing install keeps today's question.
-- Undo: ALTER TABLE app_setting DROP COLUMN launch_when_paused;

ALTER TABLE app_setting ADD COLUMN launch_when_paused TEXT NOT NULL DEFAULT 'ask'
    CHECK (launch_when_paused IN ('ask', 'resume', 'catalog'));
