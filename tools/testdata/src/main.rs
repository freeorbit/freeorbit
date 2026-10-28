//! `cargo run -p dealphabet-testdata -- <command>`. See `docs/process/test-data.md`.

use std::path::PathBuf;
use std::process::ExitCode;

use dealphabet_core::storage;
use dealphabet_testdata::degoogle_gmail::takeout::{self, Profile};
use dealphabet_testdata::{open, scenarios, DEFAULT_SEED};

const USAGE: &str = "usage:
  dealphabet-testdata list
  dealphabet-testdata scenario <name> --data <app data folder>
  dealphabet-testdata generate <profile> --format zip|tgz --out <file> [--seed N]
  dealphabet-testdata shape-check <archive>
  dealphabet-testdata fixtures --out <folder>";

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
            for s in scenarios::all() {
                println!("{:<24} {}", s.name, s.about);
            }
            Ok(())
        }
        Some("scenario") => {
            let name = args.get(1).ok_or(USAGE)?;
            let data = flag(args, "--data").ok_or(USAGE)?;
            scenario(name, PathBuf::from(data))
        }
        Some("generate") => {
            let profile = args.get(1).ok_or(USAGE)?;
            let format = flag(args, "--format").ok_or(USAGE)?;
            let out = flag(args, "--out").ok_or(USAGE)?;
            let seed = match flag(args, "--seed") {
                Some(text) => text.parse::<u64>().map_err(|_| USAGE.to_owned())?,
                None => DEFAULT_SEED,
            };
            generate(profile, format, PathBuf::from(out), seed)
        }
        Some("shape-check") => {
            let path = args.get(1).ok_or(USAGE)?;
            let report = takeout::shape_report(std::path::Path::new(path))?;
            print!("{report}");
            Ok(())
        }
        Some("fixtures") => {
            let out = flag(args, "--out").ok_or(USAGE)?;
            takeout::write_fixtures(std::path::Path::new(out))
        }
        _ => Err(USAGE.to_owned()),
    }
}

fn generate(profile: &str, format: &str, out: PathBuf, seed: u64) -> Result<(), String> {
    let profile = Profile::parse(profile)
        .ok_or_else(|| "profile must be empty, tiny, small, typical, large, or huge".to_owned())?;
    let built = takeout::build(profile, seed);
    match format {
        "zip" => takeout::write_zip(&built, &out)?,
        "tgz" => takeout::write_tgz(&built, &out)?,
        _ => return Err("format must be zip or tgz".into()),
    }
    // `file.zip` becomes `file.zip.manifest.json`, so the archive name stays intact.
    let manifest = PathBuf::from(format!("{}.manifest.json", out.display()));
    std::fs::write(&manifest, built.manifest.json()).map_err(|err| err.to_string())?;
    println!(
        "wrote {} ({}, seed {seed}) and {}",
        out.display(),
        profile.name(),
        manifest.display()
    );
    Ok(())
}

fn flag<'a>(args: &'a [String], name: &str) -> Option<&'a str> {
    let at = args.iter().position(|a| a == name)?;
    args.get(at + 1).map(String::as_str)
}

fn scenario(name: &str, data: PathBuf) -> Result<(), String> {
    let found = scenarios::find(name).ok_or_else(|| {
        let names: Vec<_> = scenarios::all().iter().map(|s| s.name).collect();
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
