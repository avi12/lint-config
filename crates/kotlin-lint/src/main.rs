//! The `kotlin-lint` command; see `cli` for the arguments. Findings print one a line, exit 1 if any, 2 on bad input.

use std::env;
use std::process::ExitCode;

use kotlin_lint::engine::lint;
use kotlin_lint::{cli, rules};

fn main() -> ExitCode {
    let options = match cli::parse(env::args().skip(1)) {
        Ok(options) => options,
        Err(message) => {
            eprintln!("kotlin-lint: {message}");
            return ExitCode::from(2);
        }
    };
    let rules = rules::all(&options.config);
    let findings = lint(&options.paths, &rules, &options.config, options.selection);
    for finding in &findings {
        println!("{finding}");
    }
    if findings.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    }
}
