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
        // The five in v0.1.0-rc.4, recorded 2026-11-11.
        "68ef2846ec4ddcce",
        "1d4c92faf4dea062",
        "7a178d8ad41676a6",
        "229dbfc6a31a2a06",
        "1b480d5761bb9712",
        // 38h: the skip list, the address a request went to, kept drafts,
        // and the debug-only test company list.
        "24a423be5f414ac0",
        // 38h2: the law an edited, unsent letter was written under before a move.
        "4c8182937994503b",
    ];

    #[test]
    fn released_migrations_are_unchanged_and_in_order() {
        freeorbit_plugin_api::assert_released_migrations(super::MIGRATIONS, RELEASED);
    }
}
