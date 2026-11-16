-- Chunk 37c: Check existing (GM-39). A run is a find or a check; a check that
-- still matches dates our guide in checked_guide; flags hold the user's
-- reason, which is never sent; Check existing keeps its own ticks.
ALTER TABLE guide_run ADD COLUMN kind TEXT NOT NULL DEFAULT 'find';
-- The user saw the run's summary and went back to the list (ERR-069).
ALTER TABLE guide_run ADD COLUMN seen INTEGER NOT NULL DEFAULT 0;
CREATE TABLE checked_guide (
    organization TEXT NOT NULL,
    task TEXT NOT NULL,
    checked TEXT NOT NULL,
    sources TEXT NOT NULL,
    PRIMARY KEY (organization, task)
);
CREATE TABLE guide_flag (
    organization TEXT NOT NULL,
    task TEXT NOT NULL,
    which TEXT NOT NULL,
    reason TEXT,
    flagged TEXT NOT NULL,
    PRIMARY KEY (organization, task)
);
CREATE TABLE guide_check_tick (
    organization TEXT PRIMARY KEY,
    ticked INTEGER NOT NULL
);
