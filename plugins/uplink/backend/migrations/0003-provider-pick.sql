CREATE TABLE provider_pick (
        id INTEGER PRIMARY KEY CHECK (id = 1),
        provider_id TEXT NOT NULL
    );
    INSERT INTO provider_pick (id, provider_id)
        SELECT 1, provider_id FROM provider_choice WHERE provider_id IS NOT NULL;
    DROP TABLE provider_choice;