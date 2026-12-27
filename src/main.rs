use clap::{Parser, Subcommand};
use pdfmd::{ConvertOptions, convert_pdf_to_markdown};

use std::fs;
use std::path::PathBuf;
use std::process;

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
    #[command(
        visible_alias = "tm",
        after_help = "Examples:\n  nyvo-pdf to-md output.pdf input.md\n  nyvo-pdf tm output.pdf input.md\n"
    )]
    ToMd { input: PathBuf, output: PathBuf },
}

fn main() {
    let cli = Cli::parse();
    match cli.commands {
        Commands::ToMd { input, output } => {
            let bytes = match fs::read(&input) {
                Ok(b) => b,
                Err(e) => {
                    eprintln!("Failed to read {}: {}", input.display(), e);
                    process::exit(1);
                }
            };
            let result = match convert_pdf_to_markdown(&bytes, &ConvertOptions::default()) {
                Ok(cr) => cr,
                Err(e) => {
                    eprintln!("Failed to convert {}: {}", input.display(), e);
                    process::exit(1);
                }
            };
            if let Err(e) = fs::write(&output, &result.markdown) {
                eprintln!("Failed to write {}: {}", output.display(), e);
                process::exit(1);
            }
            println!("Converted '{}' to '{}'", input.display(), output.display());
        }
    }
}
