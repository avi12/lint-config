//! A native linter for the house Kotlin rules: each file is parsed once with tree-sitter and every rule reads that
//! parse, files go through `rayon` in parallel, and nothing outlives its file, so a run stays in a few megabytes.

pub mod cli;
pub mod config;
pub mod engine;
pub mod finding;
mod pattern;
pub mod rules;
mod soft_keywords;
pub mod source;
mod suppression;
