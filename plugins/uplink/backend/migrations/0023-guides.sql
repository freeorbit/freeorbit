-- Chunk 37b1: the Guides tab (GM-35 to GM-40). A run, each service's part in
-- it, the guides found, and the user's ticks in Find new.
CREATE TABLE guide_run (
    id INTEGER PRIMARY KEY,
    started TEXT NOT NULL,
    cap_cents INTEGER NOT NULL,
    spent_micros INTEGER NOT NULL DEFAULT 0,
    state TEXT NOT NULL,
    said TEXT,
    stop_asked INTEGER NOT NULL DEFAULT 0
);
CREATE TABLE guide_run_service (
    run INTEGER NOT NULL,
    organization TEXT NOT NULL,
    position INTEGER NOT NULL,
    state TEXT NOT NULL,
    reason TEXT,
    estimate_cents INTEGER NOT NULL,
    cost_micros INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY (run, organization)
);
CREATE TABLE found_guide (
    organization TEXT NOT NULL,
    task TEXT NOT NULL,
    guide TEXT NOT NULL,
    run INTEGER NOT NULL,
    found TEXT NOT NULL,
    checked TEXT,
    PRIMARY KEY (organization, task)
);
CREATE TABLE guide_tick (
    organization TEXT PRIMARY KEY,
    ticked INTEGER NOT NULL
);
