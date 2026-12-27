use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser)]
#[command(
    name = "nyvo-pdf",
    version,
    about = "CLI utility for AI built in Rust 2024 converting PDF to MarkDown for less token usage"
)]
struct Cli {
    #[command(subcommand)]
    commands: Commands,
}

#[derive(Subcommand)]
#[command(rename_all = "kebab-case")]
enum Commands {
    ToMd { input: PathBuf, output: PathBuf },
}

fn main() {}
