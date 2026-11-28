-- Chunk CH-60: what the confirmation showed for each service one Suggest
-- categories run may send, its name and domains (GM-42.3, SEC-119). A row
-- whose name or domains differ when the run starts or sends, such as one a
-- scan merged a part into, is not sent. A row kept before this has shown
-- nothing, so it is not sent either.
-- Undone by dropping the two columns.

ALTER TABLE suggest_run_service ADD COLUMN shown_name TEXT NOT NULL DEFAULT '';

ALTER TABLE suggest_run_service ADD COLUMN shown_domains TEXT NOT NULL DEFAULT '[]'
    CHECK (json_valid(shown_domains) AND json_type(shown_domains) = 'array');
