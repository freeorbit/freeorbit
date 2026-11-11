//! This plugin's tables, in order. A released migration never changes; a
//! change is a new one at the end, and the test below holds that.

use freeorbit_plugin_api::Migration;

pub(crate) const MIGRATIONS: &[Migration] = &[
    "CREATE TABLE journey (
        id INTEGER PRIMARY KEY CHECK (id = 1),
        status TEXT NOT NULL
    );
    CREATE TABLE residence (
        id INTEGER PRIMARY KEY CHECK (id = 1),
        country TEXT NOT NULL,
        state TEXT
    );
    CREATE TABLE company (
        id INTEGER PRIMARY KEY,
        name TEXT NOT NULL,
        email TEXT,
        form TEXT,
        postal TEXT,
        origin TEXT NOT NULL CHECK (origin IN ('list', 'own', 'uplink')),
        slug TEXT,
        checked TEXT,
        domains TEXT NOT NULL DEFAULT '',
        reference TEXT,
        added TEXT NOT NULL
    );
    CREATE TABLE request (
        id INTEGER PRIMARY KEY,
        company_id INTEGER NOT NULL REFERENCES company (id) ON DELETE CASCADE,
        rights TEXT NOT NULL,
        correction TEXT,
        law_id TEXT,
        country TEXT NOT NULL,
        state TEXT,
        letter TEXT,
        sent_by TEXT,
        created TEXT NOT NULL
    );
    CREATE INDEX request_company ON request (company_id);",
    "ALTER TABLE request ADD COLUMN sent_on TEXT;
    ALTER TABLE request ADD COLUMN edited INTEGER NOT NULL DEFAULT 0;
    CREATE TABLE company_detail (
        company_id INTEGER PRIMARY KEY REFERENCES company (id) ON DELETE CASCADE,
        name TEXT NOT NULL DEFAULT '',
        account TEXT NOT NULL DEFAULT '',
        updated TEXT NOT NULL
    );",
    "CREATE TABLE request_event (
        id INTEGER PRIMARY KEY,
        request_id INTEGER NOT NULL REFERENCES request (id) ON DELETE CASCADE,
        kind TEXT NOT NULL,
        on_date TEXT NOT NULL,
        note TEXT NOT NULL DEFAULT '',
        value TEXT
    );
    CREATE INDEX request_event_request ON request_event (request_id);
    ALTER TABLE request ADD COLUMN received_on TEXT;",
    // Chunk 31: the letter a reminder or complaint went as, and the check after an erasure (DR-12 to DR-15).
    "ALTER TABLE request_event ADD COLUMN letter TEXT;
    ALTER TABLE request ADD COLUMN check_on TEXT;",
    // Chunk 26: each hand-over from Uplink, when and how many (DR-05).
    "CREATE TABLE handover (
        id INTEGER PRIMARY KEY,
        received TEXT NOT NULL,
        sent INTEGER NOT NULL,
        added INTEGER NOT NULL,
        already INTEGER NOT NULL
    );",
];

#[cfg(test)]
mod released_migrations {
    /// One fingerprint per migration already in someone's database. A
    /// migration is never edited, removed, or moved once listed here: a new
    /// one goes at the end of the list, and its fingerprint is added here.
    const RELEASED: &[&str] = &[
        // The five in v0.1.0-rc.4, recorded 2026-11-11.
        "68ef2846ec4ddcce",
        "1d4c92faf4dea062",
        "7a178d8ad41676a6",
        "229dbfc6a31a2a06",
        "1b480d5761bb9712",
    ];

    #[test]
    fn released_migrations_are_unchanged_and_in_order() {
        freeorbit_plugin_api::assert_released_migrations(super::MIGRATIONS, RELEASED);
    }
}
