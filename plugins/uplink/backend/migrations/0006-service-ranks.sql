ALTER TABLE found_service ADD COLUMN domains TEXT NOT NULL DEFAULT '';
    ALTER TABLE found_service ADD COLUMN addresses TEXT NOT NULL DEFAULT '';
    CREATE TABLE service_placement (
        organization TEXT PRIMARY KEY,
        category TEXT NOT NULL
    );
    CREATE TABLE category_rank (
        category TEXT PRIMARY KEY,
        position INTEGER NOT NULL
    );
    CREATE TABLE service_rank (
        organization TEXT PRIMARY KEY,
        position INTEGER NOT NULL
    );