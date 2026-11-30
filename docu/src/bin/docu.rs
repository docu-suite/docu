#[path = "../cli_support.rs"]
mod cli_support;

use std::path::PathBuf;
use std::process::ExitCode;

use clap::Parser;
use cli_support::CliResult;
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

fn main() -> ExitCode {
    let args = Args::parse();
    cli_support::finish(run(&args))
}

fn run(args: &Args) -> CliResult<()> {
    let summary = docu_core::analyze_document(&args.file)?;
    print!(
        "{}",
        render_document_summary(&args.file.display().to_string(), &summary)
    );
    Ok(())
}
