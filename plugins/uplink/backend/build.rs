//! Puts `migrations/` and `data/services/` into the binary, so a new
//! migration or guide is one new file (CS-LIST).

fn main() {
    freeorbit_build_lists::write_migrations("migrations");
    freeorbit_build_lists::write_named_files(
        "../data/services",
        ".toml",
        "FILES",
        "service_files.rs",
    );
}
