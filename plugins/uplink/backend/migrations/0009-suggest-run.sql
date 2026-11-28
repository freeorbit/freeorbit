-- Chunk CH-56: the services one Suggest categories run may send, the ones
-- its confirmation listed (GM-42.3, SEC-117). Written whole when a run
-- starts, read as it runs and resumes, and emptied when it finishes.
-- Undone by dropping the table.

CREATE TABLE suggest_run_service (
    service_id INTEGER NOT NULL PRIMARY KEY
        CONSTRAINT fk_suggest_run_service_service_id REFERENCES service (id) ON DELETE CASCADE
) STRICT;
