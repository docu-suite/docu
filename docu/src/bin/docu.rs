use std::path::PathBuf;

use clap::Parser;
use docu_core::report::render_document_summary;

#[derive(Debug, Parser)]
#[command(name = "docu")]
#[command(version)]
#[command(about = "Summarize Microsoft Office documents and suggest deeper docu tools")]
struct Args {
    /// Document to summarize.
    #[arg(value_name = "FILE_PATH")]
    file: PathBuf,
}

fn main() {
    let args = Args::parse();
    if let Err(error) = run(&args) {
        eprintln!("Error: {error}");
        std::process::exit(1);
    }
}

fn run(args: &Args) -> Result<(), Box<dyn std::error::Error>> {
    let summary = docu_core::analyze_document(&args.file)?;
    print!(
        "{}",
        render_document_summary(&args.file.display().to_string(), &summary)
    );
    Ok(())
}
