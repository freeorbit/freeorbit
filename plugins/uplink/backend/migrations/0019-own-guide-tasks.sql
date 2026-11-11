CREATE TABLE own_guide_task (
        organization TEXT NOT NULL,
        task TEXT NOT NULL,
        guide TEXT NOT NULL,
        ours_fingerprint TEXT NOT NULL,
        PRIMARY KEY (organization, task)
    );
    INSERT INTO own_guide_task (organization, task, guide, ours_fingerprint)
        SELECT organization, 'change-email', guide, ours_fingerprint FROM own_guide;
    DROP TABLE own_guide;
    ALTER TABLE own_guide_task RENAME TO own_guide;
    CREATE TABLE own_task (
        organization TEXT NOT NULL,
        id TEXT NOT NULL,
        name TEXT NOT NULL,
        position INTEGER NOT NULL,
        PRIMARY KEY (organization, id)
    );