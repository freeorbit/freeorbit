-- Chunk CH-41: one row per organization under two endings (GM-43,
-- D-GM-202). The part with less mail points at the part that leads, and
-- both stay, so nothing the user recorded on either is rewritten. A split
-- clears the pointer and keeps the parts apart, so a rescan does not merge
-- them again. 0006 merges a store scanned before this.
-- Undone only by rebuilding `service` without the two columns, as 0004
-- rebuilds `service_kind`: SQLite will not drop a column a foreign key names.

ALTER TABLE service ADD COLUMN merged_into_id INTEGER
    CONSTRAINT fk_service_merged_into_id REFERENCES service (id) ON DELETE SET NULL
    CONSTRAINT check_service_merged_into_id CHECK (merged_into_id <> id);

ALTER TABLE service ADD COLUMN is_kept_apart INTEGER NOT NULL DEFAULT 0
    CHECK (is_kept_apart IN (0, 1));

CREATE INDEX index_service_on_merged_into_id ON service (merged_into_id);
