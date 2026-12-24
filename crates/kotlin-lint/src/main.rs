//! The `kotlin-lint` command: file paths (or `@list` files with one path a line) in, findings out, exit 1 if any.

use std::process::ExitCode;
use std::{env, fs};

use kotlin_lint::engine::lint;
use kotlin_lint::rules;

fn main() -> ExitCode {
    let mut paths = Vec::new();
    for argument in env::args().skip(1) {
        match argument.strip_prefix('@') {
            Some(list) => {
                let Ok(text) = fs::read_to_string(list) else {
                    eprintln!("kotlin-lint: cannot read {list}");
                    return ExitCode::from(2);
                };
                paths.extend(
                    text.lines()
                        .filter(|line| !line.is_empty())
                        .map(str::to_owned),
                );
            }
            None => paths.push(argument),
        }
    }
    let findings = lint(&paths, &rules::all());
    for finding in &findings {
        println!("{finding}");
    }
    if findings.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    }
}
