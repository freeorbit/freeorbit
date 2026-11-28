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
        // Chunk 38v: the schema reset before release (D-APP-084).
        "c4e1384d0bc9f9f7",
        // Chunk 38s: a Gmail read keeps each page and its place (PERF-038, PERF-055).
        "eee98923351cd05c",
        // Chunk 37s: own guides keep when a side-panel proposal was saved (D-GM-178).
        "b046e54142651062",
        // Chunk CH-40: the wrote-team kind (D-GM-201).
        "4a2815701bca0800",
        // Chunk CH-41: merged rows, their pointer and the split (D-GM-202).
        "a214b9fcb65591f2",
        // Chunk CH-41: merge a store scanned before 0005 (GM-43.1).
        "678320423c43146b",
        // Chunk CH-42: the assistant's category answers (D-GM-203).
        "bfcaa4196ad3df56",
        // Chunk CH-45: the tasks the next Find new run asks (D-GM-223).
        "b398ccd77ab81248",
        // Chunk CH-56: the services a Suggest categories run may send (SEC-117).
        "122f615517b930bd",
        // Chunk CH-60: what the confirmation showed of each run service (SEC-119).
        "0538f957819edf7b",
    ];

    #[test]
    fn released_migrations_are_unchanged_and_in_order() {
        freeorbit_plugin_api::assert_released_migrations(super::MIGRATIONS, RELEASED);
    }
}
