//! What a build script uses to put a folder's files into the binary, so a new
//! file is found without editing a list (CS-LIST). Sorted, so a build does not
//! depend on the folder's order. Used only from `build.rs`; it has no
//! dependencies, and a missing folder or a bad name stops the build.

use std::fmt::Write;
use std::fs;
use std::path::{Path, PathBuf};

/// Writes `const <name>: &[(&str, &str)]` to `OUT_DIR/<out_file>`: each file in
/// `folder` (relative to the crate) ending in `extension`, as its file name and
/// its text. The crate includes it with `include!(concat!(env!("OUT_DIR"), …))`.
pub fn write_named_files(folder: &str, extension: &str, name: &str, out_file: &str) {
    let mut list = format!("const {name}: &[(&str, &str)] = &[\n");
    for (file, path) in files_in(folder, extension) {
        writeln!(list, "    ({file:?}, include_str!({path:?})),").expect("a string takes text");
    }
    list.push_str("];\n");
    write_out(out_file, &list);
}

/// Writes the schema migrations in `folder` to `OUT_DIR/migrations.rs` as an
/// array expression of their text, in number order. The crate includes it as
/// `const MIGRATIONS: &[Migration] = include!(concat!(env!("OUT_DIR"), "/migrations.rs"));`.
pub fn write_migrations(folder: &str) {
    let files = files_in(folder, ".sql");
    let names: Vec<&str> = files.iter().map(|(name, _)| name.as_str()).collect();
    if let Err(problem) = check_migration_order(&names) {
        panic!("{folder}: {problem}");
    }
    let mut list = String::from("&[\n");
    for (_, path) in &files {
        writeln!(list, "    include_str!({path:?}),").expect("a string takes text");
    }
    list.push(']');
    write_out("migrations.rs", &list);
}

/// Whether sorted migration file names run `0001-…`, `0002-…`, … with no gap,
/// no repeat, and a name after the number. SQLite's `user_version` counts
/// migrations, so a gap would shift every later one.
pub fn check_migration_order(names: &[&str]) -> Result<(), String> {
    for (n, name) in names.iter().enumerate() {
        let want = format!("{:04}-", n + 1);
        let rest = name.strip_prefix(&want);
        match rest {
            Some(rest) if rest.len() > ".sql".len() => {}
            _ => {
                return Err(format!(
                    "migration {name} should start with {want} and a name: numbers run from 0001 with no gap"
                ))
            }
        }
    }
    Ok(())
}

/// The files in `folder` ending in `extension`, sorted by name, with their
/// full paths. Tells cargo to rerun when the folder changes.
fn files_in(folder: &str, extension: &str) -> Vec<(String, PathBuf)> {
    let root = std::env::var("CARGO_MANIFEST_DIR").expect("cargo sets the manifest folder");
    let dir = Path::new(&root).join(folder);
    println!("cargo:rerun-if-changed={}", dir.display());
    let dir = dir
        .canonicalize()
        .unwrap_or_else(|_| panic!("{folder} exists"));
    let mut names: Vec<String> = fs::read_dir(&dir)
        .unwrap_or_else(|_| panic!("{folder} reads"))
        .map(|entry| entry.expect("a file in the folder reads").file_name())
        .filter_map(|name| name.into_string().ok())
        .filter(|name| name.ends_with(extension))
        .collect();
    names.sort();
    names
        .into_iter()
        .map(|name| {
            let path = dir.join(&name);
            (name, path)
        })
        .collect()
}

fn write_out(out_file: &str, text: &str) {
    let out = std::env::var("OUT_DIR").expect("cargo sets the build folder");
    fs::write(Path::new(&out).join(out_file), text).expect("the list writes");
}

#[cfg(test)]
mod tests {
    use super::check_migration_order;

    #[test]
    fn numbers_in_order_pass() {
        assert!(check_migration_order(&["0001-journey.sql", "0002-scan.sql"]).is_ok());
        assert!(check_migration_order(&[]).is_ok());
    }

    #[test]
    fn a_gap_a_repeat_or_a_bare_number_fails() {
        for bad in [
            &["0001-journey.sql", "0003-scan.sql"][..],
            &["0001-journey.sql", "0001-scan.sql"],
            &["0002-journey.sql"],
            &["0001.sql"],
            &["0001-.sql"],
            &["1-journey.sql"],
        ] {
            assert!(check_migration_order(bad).is_err(), "{bad:?}");
        }
    }
}
