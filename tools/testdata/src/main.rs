//! `cargo run -p freeorbit-testdata -- <command>`. See `docs/workflow/test-data-process.md`.

use std::path::PathBuf;
use std::process::ExitCode;

use freeorbit_core::storage;
use freeorbit_testdata::{
    coverage, open, scenarios, test_data_plugin, test_data_plugins, DEFAULT_SEED,
};

const USAGE: &str = "usage:
  freeorbit-testdata plugins
  freeorbit-testdata profiles <plugin> [--tsv]
  freeorbit-testdata list [--tsv]
  freeorbit-testdata scenario <name> --data <app data folder>
  freeorbit-testdata archive <plugin> <file> --data <app data folder> [--read]
  freeorbit-testdata generate <plugin> <profile> --format zip|tgz --out <file> [--seed N]
  freeorbit-testdata shape-check <plugin> <archive>
  freeorbit-testdata fixtures <plugin> --out <folder>
  freeorbit-testdata e2e-files <plugin> --out <folder> [--slow]
  freeorbit-testdata stale <plugin> [--chunks 13,14]
  freeorbit-testdata journeys <plugin> [--chunks 13,14]
  freeorbit-testdata covered <plugin> <story ids, comma-separated>
  freeorbit-testdata route <plugin> <story ids, comma-separated>
  freeorbit-testdata index <plugin> [--write]
  freeorbit-testdata greenmail start|stop|screen-start|screen-stop
  freeorbit-testdata model start|stop|serve";

fn main() -> ExitCode {
    // A scenario on "another computer" reaches the stand-in by these names, as the app will.
    std::env::set_var(
        "FREEORBIT_TEST_HOSTS",
        freeorbit_testdata::stand_in::TEST_HOSTS,
    );
    // Every plugin, so the stand-in model and GreenMail serve them all (D-APP-075).
    freeorbit_testdata::test_data_plugins();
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
        Some("plugins") => {
            for plugin in test_data_plugins() {
                let names: Vec<_> = plugin.profiles.iter().map(|p| p.name).collect();
                println!("{:<24} {}", plugin.id, names.join(", "));
            }
            Ok(())
        }
        Some("profiles") => {
            let plugin_id = args.get(1).ok_or(USAGE)?;
            // --tsv is for `pnpm try`: profile, then what it holds.
            let tsv = args.iter().any(|a| a == "--tsv");
            for profile in plugin(plugin_id)?.profiles {
                if tsv {
                    println!("{}\t{}", profile.name, profile.about);
                } else {
                    println!("{}", profile.name);
                }
            }
            Ok(())
        }
        Some("list") => {
            // --tsv is for `pnpm try`: plugin, plugin name, scenario, about,
            // and the mail-server hint with its newlines as `\n`.
            let tsv = args.iter().any(|a| a == "--tsv");
            for s in scenarios::listed() {
                if tsv {
                    let hint = s.mail_server.unwrap_or("").replace('\n', "\\n");
                    println!(
                        "{}\t{}\t{}\t{}\t{hint}",
                        s.plugin, s.plugin_name, s.name, s.about
                    );
                } else {
                    println!("{:<16} {:<28} {}", s.plugin, s.name, s.about);
                }
            }
            Ok(())
        }
        Some("scenario") => {
            let name = args.get(1).ok_or(USAGE)?;
            let data = flag(args, "--data").ok_or(USAGE)?;
            scenario(name, PathBuf::from(data))
        }
        Some("archive") => {
            let plugin_id = args.get(1).ok_or(USAGE)?;
            let path = args.get(2).ok_or(USAGE)?;
            let data = flag(args, "--data").ok_or(USAGE)?;
            let read_it = args.iter().any(|a| a == "--read");
            archive(plugin_id, PathBuf::from(path), PathBuf::from(data), read_it)
        }
        Some("generate") => {
            let plugin = args.get(1).ok_or(USAGE)?;
            let profile = args.get(2).ok_or(USAGE)?;
            let format = flag(args, "--format").ok_or(USAGE)?;
            let out = flag(args, "--out").ok_or(USAGE)?;
            let seed = match flag(args, "--seed") {
                Some(text) => text.parse::<u64>().map_err(|_| USAGE.to_owned())?,
                None => DEFAULT_SEED,
            };
            generate(plugin, profile, format, PathBuf::from(out), seed)
        }
        Some("shape-check") => {
            let plugin_id = args.get(1).ok_or(USAGE)?;
            let path = args.get(2).ok_or(USAGE)?;
            let report = (plugin(plugin_id)?.shape_check)(std::path::Path::new(path))?;
            print!("{report}");
            Ok(())
        }
        Some("fixtures") => {
            let plugin_id = args.get(1).ok_or(USAGE)?;
            let out = flag(args, "--out").ok_or(USAGE)?;
            (plugin(plugin_id)?.write_fixtures)(std::path::Path::new(out))
        }
        Some("e2e-files") => {
            let plugin_id = args.get(1).ok_or(USAGE)?;
            let out = PathBuf::from(flag(args, "--out").ok_or(USAGE)?);
            let slow = args.iter().any(|a| a == "--slow");
            e2e_files(plugin_id, &out, slow)
        }
        Some("stale") => {
            let plugin_id = args.get(1).ok_or(USAGE)?;
            let chunks = flag(args, "--chunks").map(|text| {
                text.split(',')
                    .map(|chunk| chunk.trim().to_owned())
                    .collect::<Vec<_>>()
            });
            stale(plugin_id, chunks.as_deref())
        }
        Some("journeys") => {
            let plugin_id = args.get(1).ok_or(USAGE)?;
            let chunks = flag(args, "--chunks").map(|text| {
                text.split(',')
                    .map(|chunk| chunk.trim().to_owned())
                    .collect::<Vec<_>>()
            });
            journeys(plugin_id, chunks.as_deref())
        }
        Some("greenmail") => match args.get(1).map(String::as_str) {
            Some("start") => {
                let server = freeorbit_testdata::greenmail::Greenmail::start_shared()?;
                println!("GreenMail is running for app-testing.");
                println!("  server:   127.0.0.1");
                println!("  port:     {} (IMAP)", server.port);
                println!("  smtp:     {} (SMTP)", server.smtp_port);
                println!("  sign in:  {}", freeorbit_testdata::greenmail::USER);
                println!("  password: {}", freeorbit_testdata::greenmail::PASSWORD);
                for seed in test_data_plugins()
                    .into_iter()
                    .filter_map(|plugin| plugin.mail_server_seed)
                {
                    println!("{}", (seed.fill)(server.port)?);
                }
                println!("Stop it with: cargo run -p freeorbit-testdata -- greenmail stop");
                Ok(())
            }
            Some("stop") => freeorbit_testdata::greenmail::Greenmail::stop_shared(),
            Some("screen-start") => freeorbit_testdata::greenmail::Greenmail::start_screen(),
            Some("screen-stop") => freeorbit_testdata::greenmail::Greenmail::stop_screen(),
            _ => Err(USAGE.to_owned()),
        },
        Some("model") => match args.get(1).map(String::as_str) {
            Some("start") => {
                freeorbit_testdata::stand_in::start()?;
                println!(
                    "The stand-in model is answering at {}.",
                    freeorbit_testdata::stand_in::address()
                );
                println!("Stop it with: cargo run -p freeorbit-testdata -- model stop");
                Ok(())
            }
            Some("stop") => freeorbit_testdata::stand_in::stop(),
            Some("serve") => freeorbit_testdata::stand_in::serve(),
            Some("runner") => freeorbit_testdata::stand_in::serve_runner(&args[2..]),
            _ => Err(USAGE.to_owned()),
        },
        Some("route") => {
            let plugin_id = args.get(1).ok_or(USAGE)?;
            // Every argument after the plugin, so `GM-01 GM-02` and `GM-01,GM-02` both work.
            let ids = args
                .get(2..)
                .filter(|rest| !rest.is_empty())
                .ok_or(USAGE)?
                .join(" ");
            route(plugin_id, &ids)
        }
        Some("index") => {
            let plugin_id = args.get(1).ok_or(USAGE)?;
            index(plugin_id, args.iter().any(|a| a == "--write"))
        }
        Some("covered") => {
            let plugin_id = args.get(1).ok_or(USAGE)?;
            // Every argument after the plugin, so `GM-01 GM-02` and `GM-01,GM-02` both work.
            let ids = args
                .get(2..)
                .filter(|rest| !rest.is_empty())
                .ok_or(USAGE)?
                .join(" ");
            covered(plugin_id, &ids)
        }
        _ => Err(USAGE.to_owned()),
    }
}

/// An area the config names, for the commands that read only its spec:
/// the app as well as each plugin.
fn spec_area(id: &str) -> Result<(), String> {
    let root = coverage::repo_root();
    if freeorbit_testdata::areas::docs(&root, id).is_some() {
        return Ok(());
    }
    let ids = freeorbit_testdata::areas::spec_areas(&root);
    Err(format!(
        "no area `{id}` in .workflow/config.json. With a test-data folder: {}",
        ids.join(", ")
    ))
}

fn plugin(id: &str) -> Result<freeorbit_testdata::TestDataPlugin, String> {
    test_data_plugin(id).ok_or_else(|| {
        let ids: Vec<_> = test_data_plugins()
            .into_iter()
            .map(|plugin| plugin.id)
            .collect();
        format!("no test-data plugin `{id}`. Known: {}", ids.join(", "))
    })
}

fn generate(
    plugin_id: &str,
    profile: &str,
    format: &str,
    out: PathBuf,
    seed: u64,
) -> Result<(), String> {
    let plugin = plugin(plugin_id)?;
    (plugin.generate)(profile, format, &out, seed)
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
    if storage::paths::app_db_path(&data).exists() {
        return Err(format!(
            "{} already has app data. A scenario starts from an empty folder.",
            data.display()
        ));
    }
    std::fs::create_dir_all(&data).map_err(|e| e.to_string())?;
    let core = freeorbit_testdata::open_for_app(&data).map_err(|e| e.to_string())?;
    (found.build)(&core).map_err(|e| e.to_string())?;
    // A sign-in is kept for the app, in place of the keychain, only when the
    // scenario names a server that is still up when the app opens: the
    // screens' GreenMail or the stand-in. One made against a short-lived
    // server would only show the app failing to reach it.
    let env = std::fs::read_to_string(data.join(freeorbit_testdata::stand_in::TEST_ENV_FILE))
        .unwrap_or_default();
    let lasting =
        env.contains("FREEORBIT_TEST_GREENMAIL") || env.contains("FREEORBIT_TEST_STAND_IN");
    if lasting && data.join(freeorbit_testdata::TEST_SECRETS_FILE).exists() {
        freeorbit_testdata::stand_in::set_test_env(
            &data,
            "FREEORBIT_TEST_SECRETS",
            freeorbit_testdata::TEST_SECRETS_FILE,
        )
        .map_err(|e| e.to_string())?;
    }
    println!("built scenario {name} in {}", data.display());
    // app-testing reads this line and opens the app on that day.
    if let Some(day) = scenarios::today_for(name) {
        println!("today: {day}");
    }
    Ok(())
}

/// Put an archive into a data folder made by `scenario`, as if the user
/// chose it in the plugin. With `--read`, read it too.
fn archive(plugin_id: &str, path: PathBuf, data: PathBuf, read_it: bool) -> Result<(), String> {
    let plugin = plugin(plugin_id)?;
    if !storage::paths::app_db_path(&data).exists() {
        return Err(format!(
            "{} has no app data. Build a scenario there first.",
            data.display()
        ));
    }
    let core = open(&data).map_err(|e| e.to_string())?;
    println!("{}", (plugin.choose_archive)(&core, &path, read_it)?);
    Ok(())
}

fn read(path: &std::path::Path) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(|err| format!("{}: {err}", path.display()))
}

/// The plugin's spec folder as one text, for the journey parser.
fn spec_folder(plugin_id: &str) -> Result<String, String> {
    use freeorbit_testdata::areas;
    let files = areas::read(&areas::folder(&coverage::repo_root(), plugin_id))?;
    Ok(areas::joined_as_sections(&files))
}

/// The files a refresh for these stories reads and edits (decided 2026-11-07).
fn route(plugin_id: &str, ids: &str) -> Result<(), String> {
    use freeorbit_testdata::areas;
    spec_area(plugin_id)?;
    let stories: Vec<_> = areas::ids_in(ids);
    if stories.is_empty() {
        return Err(format!("no story ids in `{ids}`"));
    }
    let folder = areas::folder(&coverage::repo_root(), plugin_id);
    let files = areas::read(&folder)?;
    println!("always: core.md, formats.md");
    let reached = areas::route(&files, &stories);
    if reached.is_empty() {
        println!("no area file names {ids}: the designer adds the story to the area whose flow it belongs to");
    }
    for row in &reached {
        println!(
            "{}: {} covers, {} rules, {} other",
            row.file, row.covers, row.rules, row.other
        );
    }
    for (name, bytes) in areas::large(&files) {
        if reached.iter().any(|row| row.file == name) {
            println!(
                "{name} is {} KB. Past {} KB, split it by dataset group in this refresh.",
                bytes / 1024,
                areas::LARGE_BYTES / 1024
            );
        }
    }
    Ok(())
}

/// Print or write the area index in the spec folder's README.md.
fn index(plugin_id: &str, write: bool) -> Result<(), String> {
    use freeorbit_testdata::areas;
    spec_area(plugin_id)?;
    let folder = areas::folder(&coverage::repo_root(), plugin_id);
    let files = areas::read(&folder)?;
    let table = areas::index(&files);
    if !write {
        print!("{table}");
        return Ok(());
    }
    let path = folder.join("README.md");
    let readme = read(&path)?;
    let updated =
        areas::with_index(&readme, &table).ok_or("README.md has no <!-- areas --> markers")?;
    std::fs::write(&path, updated).map_err(|err| format!("{}: {err}", path.display()))?;
    println!("wrote the index in {}", path.display());
    Ok(())
}

fn stale(plugin_id: &str, chunks: Option<&[String]>) -> Result<(), String> {
    spec_area(plugin_id)?;
    let stories = read(&coverage::stories_path(plugin_id))?;
    let covered = match std::fs::read_to_string(coverage::coverage_path(plugin_id)) {
        Ok(text) => coverage::read_covered(&text)?,
        Err(_) => Default::default(),
    };
    let only = match chunks {
        Some(chunks) => Some(coverage::chunk_stories(
            &read(&coverage::build_order_path())?,
            chunks,
        )),
        None => None,
    };
    let found = coverage::stale(&stories, &covered, only.as_deref());
    if found.is_empty() {
        println!("none");
    }
    for id in found {
        println!("{id}");
    }
    Ok(())
}

/// Where each journey starts and how its fixtures are reached (decided 2026-11-05).
/// Write what an E2E run picks, then name the typed fixtures with no file.
fn e2e_files(plugin_id: &str, out: &std::path::Path, slow: bool) -> Result<(), String> {
    use freeorbit_testdata::{e2e_files, journeys};
    let found = plugin(plugin_id)?;
    for line in e2e_files::write(&found, out, slow)?.lines {
        println!("{line}");
    }
    let spec = journeys::parse(&spec_folder(plugin_id)?);
    let missing = e2e_files::typed_without_file(&spec, &out.join("fixtures"));
    if !missing.is_empty() {
        println!(
            "typed fixtures with no file of their name ({}), fine for typed text, missing for a picked file: {}",
            missing.len(),
            missing.join(", ")
        );
    }
    Ok(())
}

fn journeys(plugin_id: &str, chunks: Option<&[String]>) -> Result<(), String> {
    use freeorbit_testdata::journeys;
    spec_area(plugin_id)?;
    let root = coverage::repo_root();
    let spec = journeys::parse(&spec_folder(plugin_id)?);
    // The app is no plugin: its scenarios are the shell's and its own states.
    let list = match test_data_plugin(plugin_id) {
        Some(found) => (found.scenarios)(),
        None if plugin_id == freeorbit_testdata::app::ID => freeorbit_testdata::scenarios::app(),
        None => Vec::new(),
    };
    let pairs: Vec<(&str, &[&str])> = list
        .iter()
        .map(|scenario| (scenario.name, scenario.states))
        .collect();
    let scenarios = journeys::scenarios_by_state(&pairs);
    let only = match chunks {
        // A built chunk has moved to chunks-done.md, and an E2E run tests built chunks.
        Some(chunks) => {
            let mut rows = read(&coverage::build_order_path())?;
            rows.push_str(&read(&root.join("docs/log/chunks-done.md"))?);
            Some(coverage::chunk_stories(&rows, chunks))
        }
        None => None,
    };
    // The area's own code and its test-data module, where a unit test would name a fixture.
    // A plugin's code is its backend; the app's is the desktop shell and the shared crates.
    let mut files = Vec::new();
    let backend = root.join(format!("plugins/{plugin_id}/backend/src"));
    let mut stack = if backend.is_dir() {
        vec![backend]
    } else {
        vec![root.join("apps"), root.join("crates")]
    };
    stack.push(root.join(format!("plugins/{plugin_id}/tools/testdata/src")));
    while let Some(path) = stack.pop() {
        let skipped = path
            .file_name()
            .is_some_and(|name| name == "node_modules" || name == "target" || name == "dist");
        if path.is_dir() && !skipped {
            for entry in std::fs::read_dir(&path).map_err(|err| err.to_string())? {
                stack.push(entry.map_err(|err| err.to_string())?.path());
            }
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            let text = read(&path)?;
            let shown = path
                .strip_prefix(&root)
                .unwrap_or(&path)
                .display()
                .to_string();
            files.push((shown, text));
        }
    }
    files.sort();
    let named = |id: &str| -> Vec<String> {
        files
            .iter()
            .filter(|(_, text)| journeys::names(text, id))
            .map(|(name, _)| name.clone())
            .collect()
    };
    if list.iter().all(|scenario| scenario.states.is_empty()) {
        println!("No {plugin_id} scenario names its journey states yet, so every start shows as no scenario.");
    }
    print!(
        "{}",
        journeys::report(&spec, &scenarios, only.as_deref(), &named)
    );
    Ok(())
}

fn covered(plugin_id: &str, ids: &str) -> Result<(), String> {
    spec_area(plugin_id)?;
    let ids = ids
        .split(|c: char| c == ',' || c.is_whitespace())
        .filter(|id| !id.is_empty())
        .map(|id| coverage::StoryId::parse(id).ok_or_else(|| format!("`{id}` is not a story id")))
        .collect::<Result<Vec<_>, _>>()?;
    let stories = read(&coverage::stories_path(plugin_id))?;
    let path = coverage::coverage_path(plugin_id);
    let mut covered = match std::fs::read_to_string(&path) {
        Ok(text) => coverage::read_covered(&text)?,
        Err(_) => Default::default(),
    };
    coverage::mark(&stories, &mut covered, &ids)?;
    std::fs::write(&path, coverage::write_covered(plugin_id, &covered))
        .map_err(|err| err.to_string())?;
    println!("wrote {}", path.display());
    Ok(())
}
