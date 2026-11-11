//! Puts `migrations/` and `data/laws/` into the binary, so a new migration
//! or law is one new file (CS-LIST).

fn main() {
    freeorbit_build_lists::write_migrations("migrations");
    freeorbit_build_lists::write_named_files("../data/laws", ".toml", "LAW_FILES", "law_files.rs");
}
