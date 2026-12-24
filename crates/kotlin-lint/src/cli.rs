//! Command-line arguments: `kotlin-lint --tool ktlint|detekt|all --config-dir <preset> --detekt-config <yml>
//! --editorconfig <path> @listfile|paths`.

use std::fs;
use std::path::PathBuf;

use crate::config::Config;
use crate::engine::ToolSelection;

/// What a run was asked to do.
pub struct Options {
    /// Which tools' rules run.
    pub selection: ToolSelection,
    /// The config with the preset, the consumer's detekt file and the `.editorconfig` laid over it.
    pub config: Config,
    /// The files to lint.
    pub paths: Vec<String>,
}

/// Parses `args` (without the program name); the error says what to fix.
pub fn parse(args: impl IntoIterator<Item = String>) -> Result<Options, String> {
    let mut args = args.into_iter();
    let mut selection = ToolSelection::All;
    let mut preset: Option<PathBuf> = None;
    let mut detekt: Vec<PathBuf> = Vec::new();
    let mut editorconfig: Vec<PathBuf> = Vec::new();
    let mut paths = Vec::new();
    while let Some(argument) = args.next() {
        match argument.as_str() {
            "--tool" => selection = tool(&value(&mut args, "--tool")?)?,
            "--config-dir" => preset = Some(value(&mut args, "--config-dir")?.into()),
            "--detekt-config" => detekt.push(value(&mut args, "--detekt-config")?.into()),
            "--editorconfig" => editorconfig.push(value(&mut args, "--editorconfig")?.into()),
            flag if flag.starts_with("--") => return Err(format!("unknown option {flag}")),
            list if list.starts_with('@') => paths.extend(read_list(list.trim_start_matches('@'))?),
            _ => paths.push(argument),
        }
    }
    let mut config = match &preset {
        Some(dir) => {
            Config::from_preset(dir).map_err(|error| format!("{}: {error}", dir.display()))?
        }
        None => Config::default(),
    };
    for path in &editorconfig {
        config
            .add_editorconfig(path)
            .map_err(|error| format!("{}: {error}", path.display()))?;
    }
    for path in &detekt {
        config
            .add_detekt(path)
            .map_err(|error| format!("{}: {error}", path.display()))?;
    }
    Ok(Options {
        selection,
        config,
        paths,
    })
}

fn value(args: &mut impl Iterator<Item = String>, flag: &str) -> Result<String, String> {
    args.next().ok_or_else(|| format!("{flag} needs a value"))
}

fn tool(name: &str) -> Result<ToolSelection, String> {
    match name {
        "ktlint" => Ok(ToolSelection::Ktlint),
        "detekt" => Ok(ToolSelection::Detekt),
        "all" => Ok(ToolSelection::All),
        other => Err(format!("--tool takes ktlint, detekt or all, not {other}")),
    }
}

fn read_list(list: &str) -> Result<Vec<String>, String> {
    let text = fs::read_to_string(list).map_err(|error| format!("{list}: {error}"))?;
    Ok(text
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(str::to_owned)
        .collect())
}
