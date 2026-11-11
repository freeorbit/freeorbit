//! Schema migrations: the type every crate's list uses, and the check that
//! keeps a released one from changing.

/// A migration is one SQL batch. Migrations run in order and are never edited
/// once released; a change is a new migration at the end.
pub type Migration = &'static str;

/// Panics when a released migration was edited, removed, or moved, or when a
/// new one has no fingerprint in `released` yet. Each crate's test calls it
/// with its own list, so a fresh install and an upgraded one end up alike:
/// SQLite's `user_version` counts migrations and never reads their text.
pub fn assert_released_migrations(migrations: &[Migration], released: &[&str]) {
    let now: Vec<String> = migrations.iter().map(|m| fingerprint(m)).collect();
    assert!(
        now.len() >= released.len(),
        "a released migration was removed"
    );
    for (n, (got, want)) in now.iter().zip(released).enumerate() {
        assert_eq!(
            got, want,
            "migration {n} changed or moved. Add new ones at the end."
        );
    }
    assert_eq!(
        now.len(),
        released.len(),
        "a new migration is not fingerprinted yet. Add these to RELEASED: {:?}",
        &now[released.len()..]
    );
}

/// FNV-1a over the migration's exact bytes, so a changed space counts.
fn fingerprint(text: &str) -> String {
    let mut hash = 0xcbf29ce484222325u64;
    for byte in text.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    format!("{hash:016x}")
}

#[cfg(test)]
mod tests {
    use super::assert_released_migrations;

    const TWO: &[&str] = &["CREATE TABLE a (x);", "CREATE TABLE b (y);"];

    #[test]
    fn unchanged_migrations_pass() {
        assert_released_migrations(TWO, &["fcf8a2efe056a176", "e144365a04ae3182"]);
    }

    #[test]
    #[should_panic(expected = "migration 0 changed or moved")]
    fn an_edited_migration_fails() {
        assert_released_migrations(&["CREATE TABLE a (x, z);", TWO[1]], &["fcf8a2efe056a176"]);
    }

    #[test]
    #[should_panic(expected = "a released migration was removed")]
    fn a_removed_migration_fails() {
        assert_released_migrations(&TWO[..1], &["fcf8a2efe056a176", "e144365a04ae3182"]);
    }

    #[test]
    #[should_panic(expected = "not fingerprinted yet")]
    fn a_new_migration_needs_its_fingerprint() {
        assert_released_migrations(TWO, &["fcf8a2efe056a176"]);
    }
}
