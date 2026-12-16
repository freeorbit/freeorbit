//! This plugin's tables: the files in `migrations/`, in number order (see
//! build.rs). Before the first release each chunk adds the next migration;
//! once released, one never changes, and the test below holds that.

use freeorbit_plugin_api::Migration;

pub(crate) const MIGRATIONS: &[Migration] = include!(concat!(env!("OUT_DIR"), "/migrations.rs"));

#[cfg(test)]
mod released_migrations {
    /// One fingerprint per migration. A new one goes at the end of the list.
    const RELEASED: &[&str] = &[
        // CH-97: the starting schema (D-APP-084).
        "14e64e4e78d12d7d",
    ];

    #[test]
    fn released_migrations_are_unchanged_and_in_order() {
        freeorbit_plugin_api::assert_released_migrations(super::MIGRATIONS, RELEASED);
    }
}
