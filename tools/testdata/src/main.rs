//! `cargo run -p dealphabet-testdata -- <command>`. See `docs/process/test-data.md`.

use std::path::PathBuf;
use std::process::ExitCode;

use dealphabet_core::storage;
use dealphabet_testdata::{open, scenarios, SCENARIOS};

const USAGE: &str = "usage:
  dealphabet-testdata list
  dealphabet-testdata scenario <name> --data <app data folder>";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::FAILURE
        }
    }
}

fn run(args: &[String]) -> Result<(), String> {
    match args.first().map(String::as_str) {
        Some("list") => {
            for s in SCENARIOS {
                println!("{:<24} {}", s.name, s.about);
            }
            Ok(())
        }
        Some("scenario") => {
            let name = args.get(1).ok_or(USAGE)?;
            let data = flag(args, "--data").ok_or(USAGE)?;
            scenario(name, PathBuf::from(data))
        }
        _ => Err(USAGE.to_owned()),
    }
}

fn flag<'a>(args: &'a [String], name: &str) -> Option<&'a str> {
    let at = args.iter().position(|a| a == name)?;
    args.get(at + 1).map(String::as_str)
}

fn scenario(name: &str, data: PathBuf) -> Result<(), String> {
    let found = scenarios::find(name).ok_or_else(|| {
        let names: Vec<_> = SCENARIOS.iter().map(|s| s.name).collect();
        format!("no scenario `{name}`. Known: {}", names.join(", "))
    })?;
    if storage::app_db_path(&data).exists() {
        return Err(format!(
            "{} already has app data. A scenario starts from an empty folder.",
            data.display()
        ));
    }
    std::fs::create_dir_all(&data).map_err(|e| e.to_string())?;
    let core = open(&data).map_err(|e| e.to_string())?;
    (found.build)(&core).map_err(|e| e.to_string())?;
    println!("built scenario {name} in {}", data.display());
    Ok(())
}
