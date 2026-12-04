//! The `dice-rs` command line.

use std::process::ExitCode;

const NAME: &str = env!("CARGO_PKG_NAME");
const VERSION: &str = env!("CARGO_PKG_VERSION");
const DESCRIPTION: &str = env!("CARGO_PKG_DESCRIPTION");

fn usage() -> String {
    format!(
        "{DESCRIPTION}

Usage: {NAME} [OPTIONS]

Options:
  -h, --help     Print help
  -V, --version  Print version"
    )
}

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    match arguments.as_slice() {
        [] => {
            println!("{}", usage());
            ExitCode::SUCCESS
        }
        [argument] if argument == "-h" || argument == "--help" => {
            println!("{}", usage());
            ExitCode::SUCCESS
        }
        [argument] if argument == "-V" || argument == "--version" => {
            println!("{NAME} {VERSION}");
            ExitCode::SUCCESS
        }
        [argument, ..] => {
            eprintln!("error: unexpected argument '{argument}'\n\n{}", usage());
            ExitCode::from(2)
        }
    }
}
