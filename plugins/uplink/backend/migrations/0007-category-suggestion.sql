-- Chunk CH-42: the assistant's answer for one service (GM-42, D-GM-203).
-- Written whole by a Suggest categories run; deleted with its service.
-- Unsorted is never an answer (D-GM-211). Undone by dropping the table.

CREATE TABLE category_suggestion (
    service_id INTEGER NOT NULL PRIMARY KEY
        CONSTRAINT fk_category_suggestion_service_id REFERENCES service (id) ON DELETE CASCADE,
    category TEXT NOT NULL CHECK (category IN (
        'finance', 'shopping', 'social', 'work', 'subscriptions', 'newsletters',
        'government', 'health'
    )),
    account TEXT NOT NULL CHECK (account IN ('yes', 'no', 'unsure')),
    suggested_on TEXT NOT NULL CHECK (suggested_on LIKE '____-__-__'),
    is_confirmed INTEGER NOT NULL DEFAULT 0 CHECK (is_confirmed IN (0, 1))
) STRICT;
