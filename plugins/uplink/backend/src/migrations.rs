//! This plugin's tables: the files in `migrations/`, in number order (see
//! build.rs). A released migration never changes; a change is a new file at
//! the end, and the test below holds that.

use freeorbit_plugin_api::Migration;

pub(crate) const MIGRATIONS: &[Migration] = include!(concat!(env!("OUT_DIR"), "/migrations.rs"));

#[cfg(test)]
mod released_migrations {
    /// One fingerprint per migration already in someone's database. A
    /// migration is never edited, removed, or moved once listed here: a new
    /// one goes at the end of the list, and its fingerprint is added here.
    const RELEASED: &[&str] = &[
        "4c440bff398cd5b4",
        "c26a63679fe572e4",
        "ae9c11ddc849c8da",
        "f3d13c49eaf48947",
        "9e56e169a8dcb2f4",
        "a27dfa51a6dbf8b9",
        "1e7b28be27909813",
        "42011cbd64f5f4be",
        "f9185306b59a516d",
        "6fb62927fdf0aa19",
        "bccec26daa67d8f1",
        "a870cf7199d61e6a",
        "4d88e3a6824d198c",
        "2760f6bb023aa6e6",
        "91dbdf6cce8c4db6",
        "cf373bb71e5be671",
        "fe948456abad6389",
        "8513b136174b0f25",
        "16de6f259bcb8f85",
        // Chunk 35: the unsubscribe link from the newest mail (GM-16).
        "b3c6dd59aba583de",
        // Chunk 38j2: the provider an IMAP copy went to, for after a re-pick (GM-04.7).
        "3d3bf0182f673bd0",
        // Chunk 38j3: the unsubscribe mail's instant, and an off-site mark (GM-16.17).
        "a5d9a180d3e81a24",
        // Chunk 37b1: the Guides tab's runs, found guides, and ticks.
        "2d089553d6ffe097",
        // Chunk 37c: run kinds, checked dates for ours, flags, and check ticks.
        "fc911909cd5b16fe",
        // Chunk 37e: Delete account asked from a Find new row (GM-36.4).
        "5b92e4ca3689500a",
        // Chunk 37m2: where the mailbox watch read to (D-GM-140).
        "4656e9bf16a1be80",
        // Chunk 37o1: the chosen Takeout files and the mail's export (D-GM-149).
        "6e5bc8fc75721600",
    ];

    #[test]
    fn released_migrations_are_unchanged_and_in_order() {
        freeorbit_plugin_api::assert_released_migrations(super::MIGRATIONS, RELEASED);
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_pick_from_the_questionnaire_survives_the_migration() {
        use freeorbit_plugin_api::rusqlite::Connection;

        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(super::MIGRATIONS[0]).unwrap();
        conn.execute_batch(super::MIGRATIONS[1]).unwrap();
        conn.execute(
            "INSERT INTO provider_choice VALUES (1, 'strong', 'skip', 'skip', 'skip', 'skip', 'tuta')",
            [],
        )
        .unwrap();
        conn.execute_batch(super::MIGRATIONS[2]).unwrap();
        let picked: String = conn
            .query_row(
                "SELECT provider_id FROM provider_pick WHERE id = 1",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(picked, "tuta");
    }
}
