//! The command door to the `dealphabet_catalog` library.

use std::process::ExitCode;

use dealphabet_catalog::cli::{run, Exit};
use dealphabet_catalog::repo::Repo;
use dealphabet_catalog::tui;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let here = std::env::current_dir().unwrap_or_default();
    if args.is_empty() && tui::can_open() {
        let opened = Repo::find(&here).and_then(tui::open);
        return match opened {
            Ok(()) => ExitCode::SUCCESS,
            Err(err) => {
                eprintln!("{err}");
                ExitCode::FAILURE
            }
        };
    }
    let Exit {
        code,
        stdout,
        stderr,
    } = run(&args, &here);
    print!("{stdout}");
    eprint!("{stderr}");
    ExitCode::from(u8::try_from(code).unwrap_or(1))
}
