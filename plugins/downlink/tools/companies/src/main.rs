//! `cargo run -p freeorbit-companies -- --from <folder> --commit <sha> --date <YYYY-MM-DD> [--out <file>]`

use std::path::PathBuf;

fn value(args: &[String], name: &str) -> Option<String> {
    args.iter()
        .position(|arg| arg == name)
        .and_then(|at| args.get(at + 1))
        .cloned()
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (Some(from), Some(commit), Some(date)) = (
        value(&args, "--from"),
        value(&args, "--commit"),
        value(&args, "--date"),
    ) else {
        eprintln!("usage: freeorbit-companies --from <folder> --commit <sha> --date <YYYY-MM-DD> [--out <file>]");
        std::process::exit(2);
    };
    let out = value(&args, "--out")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("plugins/downlink/data/companies.toml"));
    let result = freeorbit_companies::import(PathBuf::from(&from).as_path(), &commit, &date)
        .and_then(|imported| {
            let text = freeorbit_companies::write(&imported.list)?;
            std::fs::write(&out, text).map_err(|err| {
                freeorbit_companies::ImportError::new(format!("{}: {err}", out.display()))
            })?;
            Ok(imported)
        });
    match result {
        Ok(imported) => {
            println!(
                "wrote {} with {} companies, leaving out {} churches and schools",
                out.display(),
                imported.list.companies.len(),
                imported.left_out
            );
            if imported.plain_forms > 0 {
                println!(
                    "dropped {} request forms that were not https; check those companies by hand",
                    imported.plain_forms
                );
            }
        }
        Err(err) => {
            eprintln!("{err}");
            std::process::exit(1);
        }
    }
}
