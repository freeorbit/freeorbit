-- Chunk 37a: what this app spent on Claude, by local month (APP-44, D-APP-046).
-- Kept when the key is removed. Estimates are counted apart, so Settings can mark them.
CREATE TABLE claude_spend (
    month TEXT PRIMARY KEY,
    micros INTEGER NOT NULL DEFAULT 0,
    estimated_micros INTEGER NOT NULL DEFAULT 0
);
