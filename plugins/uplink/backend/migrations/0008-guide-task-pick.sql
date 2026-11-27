-- Chunk CH-45: the tasks the next Find new run asks, for every ticked
-- service (GM-36.12, D-GM-223). A task with no row keeps its default:
-- Change email and Other emails as the category says, Delete account off.
-- Undone by dropping the table.

CREATE TABLE guide_task_pick (
    task TEXT NOT NULL PRIMARY KEY
        CHECK (task IN ('change-email', 'other-emails', 'delete-account')),
    is_picked INTEGER NOT NULL CHECK (is_picked IN (0, 1))
) STRICT;
