//! Puts `migrations/` and `data/guides/` into the binary, so a new migration
//! or guide is one new file (CS-LIST).

fn main() {
    freeorbit_build_lists::write_migrations("migrations");
    freeorbit_build_lists::write_named_files(
        "../data/guides",
        ".toml",
        "GUIDE_FILES",
        "guide_files.rs",
    );
}
