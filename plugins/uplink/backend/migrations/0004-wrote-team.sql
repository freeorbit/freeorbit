-- Chunk CH-40: a kind for mail the user wrote to a team address, such as
-- support@ or claims@, which the importance score counts (GM-15.6,
-- D-GM-201, D-GM-207). SQLite cannot widen a check in place, so the table
-- is rebuilt with every row copied: no checklist row loses its kinds before
-- a rescan. Undone only by dropping the new kind's rows first.

CREATE TABLE service_kind_new (
    service_id INTEGER NOT NULL
        CONSTRAINT fk_service_kind_service_id
        REFERENCES service_scan (service_id) ON DELETE CASCADE,
    kind TEXT NOT NULL CHECK (kind IN (
        'signup', 'welcome', 'verify', 'security', 'receipt', 'invoice', 'statement',
        'order', 'shipping', 'subscription', 'newsletter', 'wrote', 'wrote-team'
    )),
    PRIMARY KEY (service_id, kind)
) STRICT;

INSERT INTO service_kind_new (service_id, kind) SELECT service_id, kind FROM service_kind;

DROP TABLE service_kind;

ALTER TABLE service_kind_new RENAME TO service_kind;
