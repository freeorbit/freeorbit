//! Lists `data/services/` for the catalog, so a new guide is one new file
//! (CS-LIST). Sorted, so a build does not depend on the folder's order.

use std::fmt::Write;
use std::path::Path;
use std::{env, fs};

fn main() {
    let root = env::var("CARGO_MANIFEST_DIR").expect("cargo sets the manifest folder");
    let dir = Path::new(&root).join("../data/services");
    println!("cargo:rerun-if-changed={}", dir.display());
    let dir = dir.canonicalize().expect("the service folder exists");
    let mut names: Vec<String> = fs::read_dir(&dir)
        .expect("the service folder reads")
        .map(|entry| entry.expect("a service file reads").file_name())
        .filter_map(|name| name.into_string().ok())
        .filter(|name| name.ends_with(".toml"))
        .collect();
    names.sort();
    let mut list = String::from("const FILES: &[(&str, &str)] = &[\n");
    for name in names {
        let path = dir.join(&name);
        writeln!(list, "    ({name:?}, include_str!({path:?})),").expect("a string takes text");
    }
    list.push_str("];\n");
    let out = env::var("OUT_DIR").expect("cargo sets the build folder");
    fs::write(Path::new(&out).join("service_files.rs"), list).expect("the list writes");
}
